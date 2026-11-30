use std::collections::{BTreeSet, HashMap};
use std::env;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::pnpm;

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Manifest {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub files: Vec<String>,
    #[serde(default)]
    pub scripts: HashMap<String, String>,
    #[serde(default)]
    pub dependencies: HashMap<String, String>,
    #[serde(default)]
    pub dev_dependencies: HashMap<String, String>,
    #[serde(default)]
    pub optional_dependencies: HashMap<String, String>,
    #[serde(default)]
    pub peer_dependencies: HashMap<String, String>,
}

#[derive(Clone, Debug)]
pub struct Package {
    pub name: String,
    pub dir: PathBuf,
    pub manifest: Manifest,
}

impl Package {
    pub fn has_script(&self, script: &str) -> bool {
        self.manifest.scripts.contains_key(script)
    }

    fn workspace_deps(&self, by_name: &HashMap<String, usize>) -> Vec<usize> {
        let mut deps = BTreeSet::new();
        for name in self
            .manifest
            .dependencies
            .keys()
            .chain(self.manifest.dev_dependencies.keys())
            .chain(self.manifest.optional_dependencies.keys())
            .chain(self.manifest.peer_dependencies.keys())
        {
            if let Some(&index) = by_name.get(name) {
                deps.insert(index);
            }
        }
        deps.into_iter().collect()
    }
}

#[derive(Debug)]
pub struct Workspace {
    pub root: PathBuf,
    pub packages: Vec<Package>,
    by_name: HashMap<String, usize>,
    by_dir: HashMap<PathBuf, usize>,
}

impl Workspace {
    pub fn discover() -> Result<Self, Box<dyn Error>> {
        let current = env::current_dir()?;
        let root = find_root(&current)?;
        let dirs = list_package_dirs(&root)?;
        let mut packages = Vec::new();
        for dir in dirs {
            if dir == root {
                continue;
            }
            let manifest_path = dir.join("package.json");
            let source = fs::read_to_string(&manifest_path).map_err(|error| {
                std::io::Error::other(format!("cannot read {}: {error}", manifest_path.display()))
            })?;
            let manifest: Manifest = serde_json::from_str(&source).map_err(|error| {
                std::io::Error::other(format!("cannot parse {}: {error}", manifest_path.display()))
            })?;
            if manifest.name.is_empty() {
                return Err(std::io::Error::other(format!(
                    "package manifest has no name: {}",
                    manifest_path.display()
                ))
                .into());
            }
            packages.push(Package {
                name: manifest.name.clone(),
                dir,
                manifest,
            });
        }
        packages.sort_by(|left, right| left.name.cmp(&right.name));
        let mut by_name = HashMap::new();
        let mut by_dir = HashMap::new();
        for (index, package) in packages.iter().enumerate() {
            if by_name.insert(package.name.clone(), index).is_some() {
                return Err(std::io::Error::other(format!(
                    "duplicate package name: {}",
                    package.name
                ))
                .into());
            }
            by_dir.insert(package.dir.clone(), index);
        }
        Ok(Self {
            root,
            packages,
            by_name,
            by_dir,
        })
    }

    pub fn select(
        &self,
        workspace: bool,
        package: Option<&str>,
        script: &str,
    ) -> Result<Vec<usize>, Box<dyn Error>> {
        if workspace {
            return Ok((0..self.packages.len()).collect());
        }
        if let Some(package) = package {
            let index = self.resolve(package)?;
            return Ok(self.build_closure(index, script));
        }
        let current = fs::canonicalize(env::current_dir()?)?;
        if let Some(index) = self.package_for_dir(&current) {
            return Ok(self.build_closure(index, script));
        }
        if current == self.root {
            return Err(std::io::Error::other(
                "run inside a child package, or pass --workspace or --package <PATH>",
            )
            .into());
        }
        Err(std::io::Error::other(format!(
            "{} is not a workspace package; pass --workspace or --package <PATH>",
            current.display()
        ))
        .into())
    }

    pub fn deps(&self, index: usize) -> Vec<usize> {
        self.packages[index]
            .workspace_deps(&self.by_name)
            .into_iter()
            .filter(|&dependency| dependency != index)
            .collect()
    }

    fn resolve(&self, package: &str) -> Result<usize, Box<dyn Error>> {
        let path = Path::new(package);
        let path = if path.is_absolute() {
            path.to_path_buf()
        } else {
            self.root.join(path)
        };
        let path = fs::canonicalize(&path).map_err(|error| {
            std::io::Error::other(format!("cannot resolve {}: {error}", path.display()))
        })?;
        self.by_dir.get(&path).copied().ok_or_else(|| {
            std::io::Error::other(format!(
                "{} is not a child package in {}",
                path.display(),
                self.root.display()
            ))
            .into()
        })
    }

    fn package_for_dir(&self, dir: &Path) -> Option<usize> {
        dir.ancestors()
            .find_map(|ancestor| self.by_dir.get(ancestor).copied())
    }

    fn build_closure(&self, start: usize, script: &str) -> Vec<usize> {
        let mut seen = BTreeSet::new();
        let mut stack = vec![start];
        while let Some(index) = stack.pop() {
            if !seen.insert(index) {
                continue;
            }
            if !self.packages[index].has_script(script) {
                continue;
            }
            for dependency in self.deps(index) {
                if self.packages[dependency].has_script(script) {
                    stack.push(dependency);
                }
            }
        }
        seen.into_iter().collect()
    }
}

fn find_root(start: &Path) -> Result<PathBuf, Box<dyn Error>> {
    for dir in start.ancestors() {
        if dir.join("pnpm-workspace.yaml").is_file() {
            return Ok(fs::canonicalize(dir)?);
        }
    }
    Err(std::io::Error::other(format!(
        "no pnpm-workspace.yaml found above {}",
        start.display()
    ))
    .into())
}

fn list_package_dirs(root: &Path) -> Result<Vec<PathBuf>, Box<dyn Error>> {
    let output = pnpm::command()
        .args(["-r", "list", "--depth", "-1", "--parseable"])
        .current_dir(root)
        .output()
        .map_err(|error| std::io::Error::other(format!("cannot run pnpm: {error}")))?;
    if !output.status.success() {
        return Err(std::io::Error::other(format!(
            "pnpm failed with {}: {}",
            output.status,
            String::from_utf8_lossy(&output.stderr).trim()
        ))
        .into());
    }
    let stdout = String::from_utf8(output.stdout)?;
    let mut dirs = Vec::new();
    for line in stdout.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let dir = fs::canonicalize(line).map_err(|error| {
            std::io::Error::other(format!("cannot resolve package path {line}: {error}"))
        })?;
        dirs.push(dir);
    }
    Ok(dirs)
}

#[cfg(test)]
pub(crate) fn test_package(name: &str, scripts: &[&str], deps: &[&str]) -> Package {
    let mut manifest = Manifest {
        name: name.to_string(),
        ..Manifest::default()
    };
    for script in scripts {
        manifest
            .scripts
            .insert((*script).to_string(), String::new());
    }
    for dependency in deps {
        manifest
            .dependencies
            .insert((*dependency).to_string(), "workspace:*".to_string());
    }
    Package {
        name: name.to_string(),
        dir: PathBuf::from(name),
        manifest,
    }
}

#[cfg(test)]
impl Workspace {
    pub(crate) fn from_packages(packages: Vec<Package>) -> Self {
        let mut by_name = HashMap::new();
        let mut by_dir = HashMap::new();
        for (index, package) in packages.iter().enumerate() {
            by_name.insert(package.name.clone(), index);
            by_dir.insert(package.dir.clone(), index);
        }
        Self {
            root: PathBuf::new(),
            packages,
            by_name,
            by_dir,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Workspace, test_package};

    fn workspace(packages: Vec<super::Package>) -> Workspace {
        Workspace::from_packages(packages)
    }

    #[test]
    fn closure_skips_unbuilt_packages_and_their_deps() {
        let workspace = workspace(vec![
            test_package("a", &["build:self"], &["b", "c"]),
            test_package("b", &["build:self"], &["d"]),
            test_package("c", &[], &["d"]),
            test_package("d", &["build:self"], &[]),
        ]);
        assert_eq!(workspace.build_closure(0, "build:self"), vec![0, 1, 3]);
    }

    #[test]
    fn closure_stops_at_non_buildable_target() {
        let workspace = workspace(vec![
            test_package("a", &[], &["b"]),
            test_package("b", &["build:self"], &[]),
        ]);
        assert_eq!(workspace.build_closure(0, "build:self"), vec![0]);
    }
}
