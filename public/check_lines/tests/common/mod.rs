use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use check_lines::{CheckOptions, CheckReport, check};

static COUNTER: AtomicU64 = AtomicU64::new(0);

pub struct TempDir(PathBuf);

impl TempDir {
    pub fn new(prefix: &str) -> Self {
        let unique = format!(
            "check_lines-{prefix}-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        );
        let path = std::env::temp_dir().join(unique);
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    pub fn write(&self, relative: &str, source: &str) {
        let path = self.0.join(relative);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(path, source).unwrap();
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub fn check_report(config: Option<&str>, files: &[(&str, &str)]) -> CheckReport {
    let temp = TempDir::new("report");
    if let Some(config) = config {
        temp.write(".lines.toml", config);
    }
    for (path, source) in files {
        temp.write(path, source);
    }
    smol::block_on(check(CheckOptions {
        root: Some(temp.path().to_path_buf()),
        config: None,
    }))
    .unwrap()
}
