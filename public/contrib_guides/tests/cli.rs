use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

struct Workspace {
    path: PathBuf,
}

impl Workspace {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "contrib-guides-cli-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&path).expect("create workspace");
        Self { path }
    }

    fn join(&self, path: &str) -> PathBuf {
        self.path.join(path)
    }
}

impl Drop for Workspace {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn write_beside_workspace_files(workspace: &Workspace) {
    fs::create_dir_all(workspace.join(".contrib")).expect("create local");
    fs::write(workspace.join(".contrib").join("custom.md"), "custom\n").expect("write custom");

    let status = Command::new(env!("CARGO_BIN_EXE_contrib_guides_cli"))
        .current_dir(&workspace.path)
        .status()
        .expect("run cli");
    assert!(status.success());
}

#[test]
fn writes_embedded_guides_beside_workspace_files() {
    let workspace = Workspace::new();
    write_beside_workspace_files(&workspace);

    let builtin = workspace.join(".contrib").join("builtin");
    let index = fs::read_to_string(builtin.join("index.md")).expect("read index");
    let ai = fs::read_to_string(builtin.join("ai.md")).expect("read ai");
    assert!(index.starts_with("# Index"));
    assert!(ai.contains("](../../AGENTS.md)"));
    assert_eq!(
        fs::read_to_string(workspace.join(".contrib").join("custom.md")).expect("read custom"),
        "custom\n"
    );
}

#[test]
fn honors_a_custom_outdir() {
    let workspace = Workspace::new();
    let status = Command::new(env!("CARGO_BIN_EXE_contrib_guides_cli"))
        .current_dir(&workspace.path)
        .args(["--outdir", "docs/guides"])
        .status()
        .expect("run cli");
    assert!(status.success());
    assert!(
        Path::new(&workspace.path)
            .join("docs/guides/index.md")
            .exists()
    );
}
