use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use ignore::WalkBuilder;
use ignore::overrides::{Override, OverrideBuilder};
use sha2::{Digest, Sha512};

use crate::workspace::Package;

const CACHE_DIR: &str = ".build_pnpm_workspace";
const CACHE_FILE: &str = "checksum";

pub fn is_fresh(package: &Package, script: &str) -> io::Result<bool> {
    let path = cache_file(package);
    let cached = match fs::read_to_string(&path) {
        Ok(text) => text.trim().to_string(),
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(error),
    };
    let current = checksum(package, script)?;
    Ok(cached == current)
}

pub fn update(package: &Package, script: &str) -> io::Result<()> {
    let value = checksum(package, script)?;
    let path = cache_file(package);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, format!("{value}\n"))
}

fn cache_file(package: &Package) -> PathBuf {
    package
        .dir
        .join("node_modules")
        .join(CACHE_DIR)
        .join(CACHE_FILE)
}

fn checksum(package: &Package, script: &str) -> io::Result<String> {
    let mut hasher = Sha512::new();
    write_bytes(&mut hasher, b"build_pnpm_workspace/v2");
    write_bytes(&mut hasher, script.as_bytes());
    let mut files = BTreeSet::new();
    match git_files(&package.dir)? {
        Some(tracked) => files.extend(tracked),
        None => files.extend(walk_files(&package.dir, has_ignore_files(&package.dir))?),
    }
    if !package.manifest.files.is_empty() {
        files.extend(scope_files(&package.dir, &package.manifest.files)?);
    }
    for relative in files {
        write_bytes(&mut hasher, normalize(&relative).as_bytes());
        let modified = fs::metadata(package.dir.join(&relative))
            .ok()
            .and_then(|metadata| metadata.modified().ok());
        write_time(&mut hasher, modified);
    }
    Ok(format!("{:x}", hasher.finalize()))
}

fn write_bytes(hasher: &mut Sha512, bytes: &[u8]) {
    hasher.update((bytes.len() as u64).to_le_bytes());
    hasher.update(bytes);
}

fn write_time(hasher: &mut Sha512, time: Option<SystemTime>) {
    match time {
        Some(time) => {
            let elapsed = time.duration_since(UNIX_EPOCH).unwrap_or_default();
            hasher.update(1u64.to_le_bytes());
            hasher.update(elapsed.as_secs().to_le_bytes());
            hasher.update((elapsed.subsec_nanos() as u64).to_le_bytes());
        }
        None => hasher.update(0u64.to_le_bytes()),
    }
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

#[cfg(test)]
mod tests;
