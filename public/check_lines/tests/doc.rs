use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use check_lines::{CheckOptions, Issue, IssueKind, check};

static COUNTER: AtomicU64 = AtomicU64::new(0);

struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Self {
        let unique = format!(
            "check_lines-doc-{}-{}",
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

fn issues_with(config: &str, path: &str, source: &str) -> Vec<Issue> {
    let temp = TempDir::new();
    temp.write(".lines.toml", config);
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

fn issues(title: usize, list: usize, path: &str, source: &str) -> Vec<Issue> {
    let config =
        format!("title = {title}\nlist = {list}\nordered_list = false\nunordered_list = false\n");
    issues_with(&config, path, source)
}

fn kinds(issues: &[Issue]) -> Vec<(u32, IssueKind, u32)> {
    issues
        .iter()
        .map(|issue| (issue.line.unwrap(), issue.kind, issue.actual))
        .collect()
}

#[test]
fn markdown_checks_titles_and_subtitles() {
    let source = "# A long title\n\n## A long subtitle\n";
    let found = issues(10, 80, "README.md", source);
    assert_eq!(
        kinds(&found),
        vec![(1, IssueKind::Title, 12), (3, IssueKind::Title, 15)]
    );
}

#[test]
fn markdown_checks_list_item_content_width() {
    let source = "- short\n* a list item that is long\n1. ordered item long\n";
    let found = issues(65, 10, "README.md", source);
    assert_eq!(
        kinds(&found),
        vec![(2, IssueKind::List, 24), (3, IssueKind::List, 17)]
    );
}

#[test]
fn markdown_skips_fenced_code_blocks() {
    let source = "# visible\n```md\n# hidden heading\n- hidden list item\n```\n";
    let found = issues(5, 5, "README.md", source);
    assert_eq!(kinds(&found), vec![(1, IssueKind::Title, 7)]);
}

#[test]
fn rust_doc_comments_are_checked_as_markdown() {
    let source = "/// # A long title\n/// - a long list item\n//! ## A long subtitle\n";
    let found = issues(10, 10, "lib.rs", source);
    assert_eq!(
        kinds(&found),
        vec![
            (1, IssueKind::Title, 12),
            (2, IssueKind::List, 16),
            (3, IssueKind::Title, 15)
        ]
    );
}

#[test]
fn line_comments_are_checked_as_markdown() {
    let source = "// # A long title\n// - a long list item\n";
    let found = issues(10, 10, "app.ts", source);
    assert_eq!(
        kinds(&found),
        vec![(1, IssueKind::Title, 12), (2, IssueKind::List, 16)]
    );
}

#[test]
fn block_comments_strip_decoration() {
    let source = "/**\n * # A long title\n * - a long list item\n */\n";
    let found = issues(10, 10, "lib.rs", source);
    assert_eq!(
        kinds(&found),
        vec![(2, IssueKind::Title, 12), (3, IssueKind::List, 16)]
    );
}

#[test]
fn html_comments_are_checked() {
    let source = "<!--\n# A long title\n- a long list item\n-->\n";
    let found = issues(10, 10, "page.html", source);
    assert_eq!(
        kinds(&found),
        vec![(2, IssueKind::Title, 12), (3, IssueKind::List, 16)]
    );
}

#[test]
fn hash_comments_strip_the_comment_marker() {
    let config = r##"
title = 10
list = 10
ordered_list = false
unordered_list = false

[[comments]]
include = ["**/*.py"]
line = ["#"]
"##;
    let source = "# # A long title\n# - a long list item\n";
    let found = issues_with(config, "script.py", source);
    assert_eq!(
        kinds(&found),
        vec![(1, IssueKind::Title, 12), (2, IssueKind::List, 16)]
    );
}

#[test]
fn closing_hashes_do_not_count_toward_title_width() {
    let found = issues(5, 80, "README.md", "## Title ##\n");
    assert!(found.is_empty());
}

#[test]
fn trailing_code_comment_is_not_a_doc_line() {
    let source = "let value = 1; // # A long title\n";
    let found = issues(5, 80, "app.ts", source);
    assert!(found.is_empty());
}
