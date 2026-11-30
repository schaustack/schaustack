use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use check_lines::{CheckOptions, Issue, IssueKind, check};

static COUNTER: AtomicU64 = AtomicU64::new(0);

struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Self {
        let unique = format!(
            "check_lines-lists-{}-{}",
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

    fn write(&self, relative: &str, source: &str) {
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

fn issues(config: Option<&str>, path: &str, source: &str) -> Vec<Issue> {
    let temp = TempDir::new();
    if let Some(config) = config {
        temp.write(".lines.toml", config);
    }
    temp.write(path, source);
    let report = smol::block_on(check(CheckOptions {
        root: Some(temp.path().to_path_buf()),
        config: None,
    }))
    .unwrap();
    report
        .checked
        .into_iter()
        .find(|file| file.path == path)
        .unwrap()
        .issues
}

#[test]
fn ordered_list_below_default_minimum_is_reported() {
    let found = issues(None, "README.md", "1. one\n2. two\n");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].kind, IssueKind::OrderedListCount);
    assert_eq!(found[0].line, Some(1));
    assert_eq!(found[0].actual, 2);
    assert_eq!(found[0].limit, 3);
}

#[test]
fn ordered_list_inside_default_range_passes() {
    let found = issues(None, "README.md", "1. one\n2. two\n3. three\n");
    assert!(found.is_empty());
}

#[test]
fn ordered_list_above_default_maximum_is_reported() {
    let source = (1..=10)
        .map(|index| format!("{index}. item\n"))
        .collect::<String>();
    let found = issues(None, "README.md", &source);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].kind, IssueKind::OrderedListCount);
    assert_eq!(found[0].actual, 10);
    assert_eq!(found[0].limit, 9);
}

#[test]
fn unordered_list_count_is_disabled_by_default() {
    let found = issues(None, "README.md", "- one\n- two\n");
    assert!(found.is_empty());
}

#[test]
fn unordered_list_count_is_checked_when_enabled() {
    let found = issues(
        Some("unordered_list = true\n"),
        "README.md",
        "- one\n- two\n",
    );
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].kind, IssueKind::UnorderedListCount);
    assert_eq!(found[0].actual, 2);
    assert_eq!(found[0].limit, 3);
}

#[test]
fn false_disables_ordered_list_count() {
    let found = issues(
        Some("ordered_list = false\n"),
        "README.md",
        "1. one\n2. two\n",
    );
    assert!(found.is_empty());
}

#[test]
fn list_count_alias_disables_ordered_list_count() {
    let found = issues(
        Some("ordered_list_count = false\n"),
        "README.md",
        "1. one\n2. two\n",
    );
    assert!(found.is_empty());
}

#[test]
fn custom_list_bounds_replace_the_default_range() {
    let config = "ordered_list_min = 1\nordered_list_max = 2\n";
    let inside = issues(Some(config), "README.md", "1. one\n2. two\n");
    assert!(inside.is_empty());
    let found = issues(Some(config), "README.md", "1. one\n2. two\n3. three\n");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].actual, 3);
    assert_eq!(found[0].limit, 2);
}

#[test]
fn rule_overrides_list_count_bounds() {
    let config = r#"
[[config]]
name = "docs"
include = ["**/*.md"]
ordered_list_min = 1
ordered_list_max = 2
"#;
    let found = issues(Some(config), "README.md", "1. one\n2. two\n");
    assert!(found.is_empty());
}

#[test]
fn nested_wrapped_and_blank_lines_keep_one_list() {
    let source = concat!(
        "1. one that wraps\n",
        "   onto the next line\n\n",
        "2. two\n",
        "   1. nested a\n",
        "   2. nested b\n",
        "3. three\n",
    );
    let found = issues(None, "README.md", source);
    assert!(found.is_empty());
}

#[test]
fn fenced_code_items_are_not_counted() {
    let source = "1. one\n2. two\n3. three\n\n```md\n1. hidden\n2. hidden\n```\n";
    let found = issues(None, "README.md", source);
    assert!(found.is_empty());
}

#[test]
fn comment_doc_lists_are_counted() {
    let found = issues(None, "lib.rs", "/// 1. one\n/// 2. two\n");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].kind, IssueKind::OrderedListCount);
    assert_eq!(found[0].actual, 2);
    assert_eq!(found[0].limit, 3);
}
