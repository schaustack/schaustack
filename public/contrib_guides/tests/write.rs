use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use contrib_guides::{WriteOptions, write_guides};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

struct Workspace {
    path: PathBuf,
}

impl Workspace {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "contrib-guides-write-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&path).expect("create workspace");
        Self { path }
    }

    fn options(&self, out_dir: PathBuf, source_root: Option<&str>) -> WriteOptions {
        WriteOptions {
            out_dir,
            root: Some(self.path.clone()),
            source_root: source_root.map(PathBuf::from),
        }
    }
}

impl Drop for Workspace {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn write(workspace: &Workspace, guides: &[(&str, &str)], out_dir: PathBuf, source: Option<&str>) {
    write_guides(guides, &workspace.options(out_dir, source)).expect("write guides");
}

#[test]
fn writes_guides_in_name_order() {
    let workspace = Workspace::new();
    let out_dir = workspace.path.join(".contrib");
    let written = write_guides(
        &[("node.md", "node\n"), ("index.md", "index\n")],
        &workspace.options(out_dir.clone(), None),
    )
    .expect("write guides");

    let names = written
        .iter()
        .map(|guide| guide.name.as_str())
        .collect::<Vec<_>>();
    assert_eq!(names, ["index.md", "node.md"]);
    assert_eq!(
        fs::read_to_string(out_dir.join("index.md")).expect("read index"),
        "index\n"
    );
}

#[test]
fn creates_nested_directories() {
    let workspace = Workspace::new();
    let out_dir = workspace.path.join("out");
    write(
        &workspace,
        &[("tests/node.md", "node\n")],
        out_dir.clone(),
        None,
    );

    assert!(out_dir.join("tests").join("node.md").exists());
}

#[test]
fn replaces_existing_content() {
    let workspace = Workspace::new();
    let out_dir = workspace.path.join(".contrib");
    write(
        &workspace,
        &[("index.md", "first\n")],
        out_dir.clone(),
        None,
    );
    write(
        &workspace,
        &[("index.md", "second\n")],
        out_dir.clone(),
        None,
    );

    assert_eq!(
        fs::read_to_string(out_dir.join("index.md")).expect("read index"),
        "second\n"
    );
}

#[test]
fn removes_guides_dropped_from_the_map() {
    let workspace = Workspace::new();
    let out_dir = workspace.path.join(".contrib");
    write(
        &workspace,
        &[("index.md", "index\n"), ("old.md", "old\n")],
        out_dir.clone(),
        None,
    );
    write(
        &workspace,
        &[("index.md", "index\n")],
        out_dir.clone(),
        None,
    );

    assert!(!out_dir.join("old.md").exists());
    assert!(out_dir.join("index.md").exists());
}

#[test]
fn keeps_files_outside_the_manifest() {
    let workspace = Workspace::new();
    let out_dir = workspace.path.join(".contrib");
    write(
        &workspace,
        &[("index.md", "index\n")],
        out_dir.clone(),
        None,
    );
    fs::write(out_dir.join("notes.txt"), "keep\n").expect("write notes");
    write(
        &workspace,
        &[("index.md", "index\n")],
        out_dir.clone(),
        None,
    );

    assert_eq!(
        fs::read_to_string(out_dir.join("notes.txt")).expect("read notes"),
        "keep\n"
    );
}

#[test]
fn rewrites_outward_links() {
    let workspace = Workspace::new();
    let out_dir = workspace.path.join(".contrib");
    write(
        &workspace,
        &[("ai.md", "See [AGENTS](../../../AGENTS.md).\n")],
        out_dir.clone(),
        Some("public/contrib_guides/contents"),
    );

    assert_eq!(
        fs::read_to_string(out_dir.join("ai.md")).expect("read ai"),
        "See [AGENTS](../AGENTS.md).\n"
    );
}

#[test]
fn keeps_workspace_files_beside_builtin() {
    let workspace = Workspace::new();
    let local = workspace.path.join(".contrib");
    fs::create_dir_all(&local).expect("create local");
    fs::write(local.join("custom.md"), "custom\n").expect("write custom");
    write(
        &workspace,
        &[("index.md", "index\n")],
        local.join("builtin"),
        None,
    );

    assert_eq!(
        fs::read_to_string(local.join("custom.md")).expect("read custom"),
        "custom\n"
    );
}

#[test]
fn removes_an_unchanged_flat_guide() {
    let workspace = Workspace::new();
    let local = workspace.path.join(".contrib");
    fs::create_dir_all(&local).expect("create local");
    fs::write(local.join("index.md"), "index\n").expect("write index");
    fs::write(local.join(".contrib.json"), "[\"index.md\"]\n").expect("write manifest");
    write(
        &workspace,
        &[("index.md", "index\n")],
        local.join("builtin"),
        None,
    );

    assert!(!local.join("index.md").exists());
    assert!(!local.join(".contrib.json").exists());
    assert!(local.join("builtin").join("index.md").exists());
}

#[test]
fn keeps_an_edited_flat_guide() {
    let workspace = Workspace::new();
    let local = workspace.path.join(".contrib");
    fs::create_dir_all(&local).expect("create local");
    fs::write(local.join("index.md"), "custom\n").expect("write index");
    fs::write(local.join(".contrib.json"), "[\"index.md\"]\n").expect("write manifest");
    write(
        &workspace,
        &[("index.md", "index\n")],
        local.join("builtin"),
        None,
    );

    assert_eq!(
        fs::read_to_string(local.join("index.md")).expect("read index"),
        "custom\n"
    );
    assert!(!local.join(".contrib.json").exists());
}

#[test]
fn keeps_a_flat_guide_missing_from_the_set() {
    let workspace = Workspace::new();
    let local = workspace.path.join(".contrib");
    fs::create_dir_all(&local).expect("create local");
    fs::write(local.join("old.md"), "old\n").expect("write old");
    fs::write(local.join(".contrib.json"), "[\"old.md\"]\n").expect("write manifest");
    write(
        &workspace,
        &[("index.md", "index\n")],
        local.join("builtin"),
        None,
    );

    assert_eq!(
        fs::read_to_string(local.join("old.md")).expect("read old"),
        "old\n"
    );
    assert!(!local.join(".contrib.json").exists());
}

#[test]
fn does_not_delete_through_a_symlinked_directory() {
    let workspace = Workspace::new();
    let local = workspace.path.join(".contrib");
    let outside = workspace.path.join("outside");
    fs::create_dir_all(&local).expect("create local");
    fs::create_dir_all(&outside).expect("create outside");
    fs::write(outside.join("index.md"), "index\n").expect("write outside index");
    if link_dir(&outside, &local.join("link")).is_err() {
        return;
    }
    fs::write(local.join(".contrib.json"), "[\"link/index.md\"]\n").expect("write manifest");
    write(
        &workspace,
        &[("link/index.md", "index\n")],
        local.join("builtin"),
        None,
    );

    assert_eq!(
        fs::read_to_string(outside.join("index.md")).expect("read outside index"),
        "index\n"
    );
}

#[cfg(windows)]
fn link_dir(target: &Path, link: &Path) -> std::io::Result<()> {
    std::os::windows::fs::symlink_dir(target, link)
}

#[cfg(unix)]
fn link_dir(target: &Path, link: &Path) -> std::io::Result<()> {
    std::os::unix::fs::symlink(target, link)
}
