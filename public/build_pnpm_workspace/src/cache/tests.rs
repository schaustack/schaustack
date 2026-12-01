use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use super::{checksum, literal_matches, scope_files};
use crate::workspace::{Manifest, Package};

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
fn matches_literal_paths() {
    assert!(literal_matches("dist", Path::new("dist/a.js")));
    assert!(literal_matches("dist/a.js", Path::new("dist/a.js")));
    assert!(!literal_matches("dist", Path::new("dist2/a.js")));
    assert!(!literal_matches("dist/a.js", Path::new("dist/a.js.map")));
}

/// Scoped files expand directories and glob patterns.
///
/// The literal `dist` expands to every file below it, while `src/*.ts`
/// matches one level only, and the result is sorted for comparison.
#[test]
fn expands_globs_and_dirs() {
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
fn applies_literal_negations() {
    let temp = TempDir::new();
    fs::create_dir_all(temp.path().join("dist/nested")).unwrap();
    fs::write(temp.path().join("dist/a.js"), "a").unwrap();
    fs::write(temp.path().join("dist/nested/b.js"), "b").unwrap();
    let files = scope_files(temp.path(), &patterns(&["dist", "!dist/nested"])).unwrap();
    assert_eq!(normalize(&files), vec!["dist/a.js"]);
}

#[test]
fn applies_glob_negations() {
    let temp = TempDir::new();
    fs::create_dir_all(temp.path().join("src")).unwrap();
    fs::write(temp.path().join("src/a.ts"), "a").unwrap();
    fs::write(temp.path().join("src/a.test.ts"), "test").unwrap();
    let files = scope_files(temp.path(), &patterns(&["src/**", "!src/**/*.test.ts"])).unwrap();
    assert_eq!(normalize(&files), vec!["src/a.ts"]);
}

#[test]
fn hashes_as_sha512() {
    let temp = TempDir::new();
    fs::write(temp.path().join("index.ts"), "export {}\n").unwrap();
    let package = Package {
        name: "fixture".to_string(),
        dir: temp.path().to_path_buf(),
        manifest: Manifest::default(),
    };
    let value = checksum(&package, "build:self").unwrap();
    assert_eq!(value.len(), 128);
    assert!(value.chars().all(|character| character.is_ascii_hexdigit()));
}
