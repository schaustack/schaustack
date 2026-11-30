use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use ignore::WalkBuilder;
use ignore::overrides::{Override, OverrideBuilder};

use crate::workspace::Package;

const CACHE_DIR: &str = ".build_pnpm_workspace";
const CACHE_FILE: &str = "checksum";
const HASH_OFFSET: u128 = 0x6c62_272e_07bb_0142_62b8_2175_6295_c58d;
const HASH_PRIME: u128 = 0x0000_0000_0100_0000_0000_0000_0000_013b;

pub fn is_fresh(package: &Package, script: &str) -> io::Result<bool> {
    let path = cache_file(package);
    let cached = match fs::read_to_string(&path) {
        Ok(text) => text.trim().to_string(),
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(error),
    };
    let current = checksum(package, script)?;
    Ok(cached == format!("{current:032x}"))
}

pub fn update(package: &Package, script: &str) -> io::Result<()> {
    let value = checksum(package, script)?;
    let path = cache_file(package);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, format!("{value:032x}\n"))
}

fn cache_file(package: &Package) -> PathBuf {
    package
        .dir
        .join("node_modules")
        .join(CACHE_DIR)
        .join(CACHE_FILE)
}

fn checksum(package: &Package, script: &str) -> io::Result<u128> {
    let mut hasher = Checksum::new();
    hasher.write_string("build_pnpm_workspace/v1");
    hasher.write_string(script);
    let mut files = BTreeSet::new();
    match git_files(&package.dir)? {
        Some(tracked) => files.extend(tracked),
        None => files.extend(walk_files(&package.dir, has_ignore_files(&package.dir))?),
    }
    if !package.manifest.files.is_empty() {
        files.extend(scope_files(&package.dir, &package.manifest.files)?);
    }
    for relative in files {
        hasher.write_path(&relative);
        let modified = fs::metadata(package.dir.join(&relative))
            .ok()
            .and_then(|metadata| metadata.modified().ok());
        hasher.write_time(modified);
    }
    Ok(hasher.finish())
}

fn git_files(dir: &Path) -> io::Result<Option<Vec<PathBuf>>> {
    let output = match Command::new("git")
        .arg("-C")
        .arg(dir)
        .arg("ls-files")
        .arg("-z")
        .output()
    {
        Ok(output) => output,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    if !output.status.success() {
        return Ok(None);
    }
    let mut files = Vec::new();
    for entry in output.stdout.split(|&byte| byte == 0) {
        if entry.is_empty() {
            continue;
        }
        let path = String::from_utf8_lossy(entry).replace('\\', "/");
        if !path.is_empty() {
            files.push(PathBuf::from(path));
        }
    }
    Ok(Some(files))
}

fn has_ignore_files(dir: &Path) -> bool {
    dir.ancestors()
        .any(|ancestor| ancestor.join(".gitignore").is_file() || ancestor.join(".ignore").is_file())
}

fn walk_files(dir: &Path, respect_ignores: bool) -> io::Result<Vec<PathBuf>> {
    let mut builder = WalkBuilder::new(dir);
    builder.hidden(false);
    if respect_ignores {
        builder
            .require_git(false)
            .parents(true)
            .ignore(true)
            .git_ignore(true)
            .git_global(false)
            .git_exclude(false);
    } else {
        builder
            .parents(false)
            .ignore(false)
            .git_ignore(false)
            .git_global(false)
            .git_exclude(false);
    }
    builder.filter_entry(|entry| {
        let name = entry.file_name();
        name != OsStr::new("node_modules") && name != OsStr::new(".git")
    });
    let mut files = Vec::new();
    for result in builder.build() {
        let entry = result.map_err(|error| io::Error::other(error.to_string()))?;
        if !entry.file_type().is_some_and(|kind| kind.is_file()) {
            continue;
        }
        if let Ok(relative) = entry.path().strip_prefix(dir)
            && !relative.as_os_str().is_empty()
        {
            files.push(relative.to_path_buf());
        }
    }
    Ok(files)
}

fn scope_files(dir: &Path, patterns: &[String]) -> io::Result<Vec<PathBuf>> {
    let mut include_literals = Vec::new();
    let mut include_globs = Vec::new();
    let mut exclude_literals = Vec::new();
    let mut exclude_globs = Vec::new();
    for pattern in patterns {
        let mut pattern = pattern.replace('\\', "/");
        let negative = pattern.starts_with('!');
        if negative {
            pattern.remove(0);
        }
        while let Some(rest) = pattern.strip_prefix("./") {
            pattern = rest.to_string();
        }
        pattern = pattern.trim_end_matches('/').to_string();
        if pattern.is_empty() {
            continue;
        }
        if pattern.contains(['*', '?', '[', '{']) {
            if negative {
                exclude_globs.push(format!("!{pattern}"));
            } else {
                include_globs.push(pattern);
            }
        } else if negative {
            exclude_literals.push(pattern);
        } else {
            include_literals.push(pattern);
        }
    }
    if include_literals.is_empty() && include_globs.is_empty() {
        return Ok(Vec::new());
    }
    let include_overrides = build_overrides(dir, &include_globs)?;
    let exclude_overrides = build_overrides(dir, &exclude_globs)?;
    let mut files = Vec::new();
    for relative in walk_files(dir, false)? {
        let absolute = dir.join(&relative);
        let included = include_literals
            .iter()
            .any(|pattern| literal_matches(pattern, &relative))
            || include_overrides
                .as_ref()
                .is_some_and(|overrides| overrides.matched(&absolute, false).is_whitelist());
        if !included {
            continue;
        }
        let excluded = exclude_literals
            .iter()
            .any(|pattern| literal_matches(pattern, &relative))
            || exclude_overrides
                .as_ref()
                .is_some_and(|overrides| overrides.matched(&absolute, false).is_ignore());
        if !excluded {
            files.push(relative);
        }
    }
    Ok(files)
}

fn build_overrides(dir: &Path, globs: &[String]) -> io::Result<Option<Override>> {
    if globs.is_empty() {
        return Ok(None);
    }
    let mut builder = OverrideBuilder::new(dir);
    for glob in globs {
        builder
            .add(glob)
            .map_err(|error| io::Error::other(error.to_string()))?;
    }
    let overrides = builder
        .build()
        .map_err(|error| io::Error::other(error.to_string()))?;
    Ok(Some(overrides))
}

fn literal_matches(pattern: &str, relative: &Path) -> bool {
    let path = normalize(relative);
    path == pattern
        || path
            .strip_prefix(pattern)
            .is_some_and(|rest| rest.starts_with('/'))
}

fn normalize(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

struct Checksum(u128);

impl Checksum {
    fn new() -> Self {
        Self(HASH_OFFSET)
    }
    fn write(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.0 ^= byte as u128;
            self.0 = self.0.wrapping_mul(HASH_PRIME);
        }
    }
    fn write_u64(&mut self, value: u64) {
        self.write(&value.to_le_bytes());
    }
    fn write_string(&mut self, value: &str) {
        self.write_u64(value.len() as u64);
        self.write(value.as_bytes());
    }
    fn write_path(&mut self, path: &Path) {
        self.write_string(&normalize(path));
    }
    fn write_time(&mut self, time: Option<SystemTime>) {
        match time {
            Some(time) => {
                let elapsed = time.duration_since(UNIX_EPOCH).unwrap_or_default();
                self.write_u64(1);
                self.write_u64(elapsed.as_secs());
                self.write_u64(elapsed.subsec_nanos() as u64);
            }
            None => self.write_u64(0),
        }
    }
    fn finish(&self) -> u128 {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicU64, Ordering};

    use super::{literal_matches, scope_files};

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    struct TempDir(PathBuf);

    impl TempDir {
        fn new() -> Self {
            let unique = format!(
                "build_pnpm_workspace-{}-{}",
                std::process::id(),
                COUNTER.fetch_add(1, Ordering::Relaxed)
            );
            let path = std::env::temp_dir().join(unique);
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }
        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn normalize(paths: &[PathBuf]) -> Vec<String> {
        let mut paths = paths
            .iter()
            .map(|path| path.to_string_lossy().replace('\\', "/"))
            .collect::<Vec<_>>();
        paths.sort();
        paths
    }

    fn patterns(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    #[test]
    fn literal_matches_directories_and_files() {
        assert!(literal_matches("dist", Path::new("dist/a.js")));
        assert!(literal_matches("dist/a.js", Path::new("dist/a.js")));
        assert!(!literal_matches("dist", Path::new("dist2/a.js")));
        assert!(!literal_matches("dist/a.js", Path::new("dist/a.js.map")));
    }

    #[test]
    fn scope_files_expands_directories_and_globs() {
        let temp = TempDir::new();
        fs::create_dir_all(temp.path().join("dist/nested")).unwrap();
        fs::write(temp.path().join("dist/a.js"), "a").unwrap();
        fs::write(temp.path().join("dist/nested/b.js"), "b").unwrap();
        fs::create_dir_all(temp.path().join("src")).unwrap();
        fs::write(temp.path().join("src/c.ts"), "c").unwrap();
        let files = scope_files(temp.path(), &patterns(&["dist", "src/*.ts"])).unwrap();
        assert_eq!(
            normalize(&files),
            vec!["dist/a.js", "dist/nested/b.js", "src/c.ts"]
        );
    }

    #[test]
    fn scope_files_applies_literal_negations() {
        let temp = TempDir::new();
        fs::create_dir_all(temp.path().join("dist/nested")).unwrap();
        fs::write(temp.path().join("dist/a.js"), "a").unwrap();
        fs::write(temp.path().join("dist/nested/b.js"), "b").unwrap();
        let files = scope_files(temp.path(), &patterns(&["dist", "!dist/nested"])).unwrap();
        assert_eq!(normalize(&files), vec!["dist/a.js"]);
    }

    #[test]
    fn scope_files_applies_glob_negations() {
        let temp = TempDir::new();
        fs::create_dir_all(temp.path().join("src")).unwrap();
        fs::write(temp.path().join("src/a.ts"), "a").unwrap();
        fs::write(temp.path().join("src/a.test.ts"), "test").unwrap();
        let files = scope_files(temp.path(), &patterns(&["src/**", "!src/**/*.test.ts"])).unwrap();
        assert_eq!(normalize(&files), vec!["src/a.ts"]);
    }
}
