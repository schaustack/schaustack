mod common;

use check_lines::{Issue, IssueKind};

use common::check_report;

fn issues_with(config: &str, path: &str, source: &str) -> Vec<Issue> {
    check_report(Some(config), &[(path, source)])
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
fn checks_markdown_titles() {
    let source = "# A long title\n\n## A long subtitle\n";
    let found = issues(10, 80, "README.md", source);
    assert_eq!(
        kinds(&found),
        vec![(1, IssueKind::Title, 12), (3, IssueKind::Title, 15)]
    );
}

#[test]
fn checks_list_width() {
    let source = "- short\n* a list item that is long\n1. ordered item long\n";
    let found = issues(65, 10, "README.md", source);
    assert_eq!(
        kinds(&found),
        vec![(2, IssueKind::List, 24), (3, IssueKind::List, 17)]
    );
}

#[test]
fn skips_fenced_code() {
    let source = "# visible\n```md\n# hidden heading\n- hidden list item\n```\n";
    let found = issues(5, 5, "README.md", source);
    assert_eq!(kinds(&found), vec![(1, IssueKind::Title, 7)]);
}

/// Rust doc comments are checked as markdown prose.
///
/// Inner `//!` and outer `///` comments both contribute their headings and
/// list items, so one file reports a title and a list issue on different
/// source lines.
#[test]
fn checks_rust_docs() {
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
fn checks_line_comments() {
    let source = "// # A long title\n// - a long list item\n";
    let found = issues(10, 10, "app.ts", source);
    assert_eq!(
        kinds(&found),
        vec![(1, IssueKind::Title, 12), (2, IssueKind::List, 16)]
    );
}

/// Block comment decoration is stripped before markdown checks.
///
/// The leading `*` on continuation lines is decoration, not text, so the
/// heading and list item widths are measured from the content alone.
#[test]
fn strips_block_markers() {
    let source = "/**\n * # A long title\n * - a long list item\n */\n";
    let found = issues(10, 10, "lib.rs", source);
    assert_eq!(
        kinds(&found),
        vec![(2, IssueKind::Title, 12), (3, IssueKind::List, 16)]
    );
}

#[test]
fn checks_html_comments() {
    let source = "<!--\n# A long title\n- a long list item\n-->\n";
    let found = issues(10, 10, "page.html", source);
    assert_eq!(
        kinds(&found),
        vec![(2, IssueKind::Title, 12), (3, IssueKind::List, 16)]
    );
}

/// Custom hash markers are stripped before markdown is parsed.
///
/// The config maps Python files to `#` line comments, so the marker and the
/// heading hashes stay distinct and the reported widths match the text after
/// the comment marker.
#[test]
fn strips_hash_markers() {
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

/// Closing heading hashes do not count toward title width.
///
/// `## Title ##` is five visible characters including the spaces, so it fits
/// the stricter limit only when the trailing hashes are removed first.
#[test]
fn ignores_closing_hashes() {
    let found = issues(5, 80, "README.md", "## Title ##\n");
    assert!(found.is_empty());
}

#[test]
fn ignores_trailing_comments() {
    let source = "let value = 1; // # A long title\n";
    let found = issues(5, 80, "app.ts", source);
    assert!(found.is_empty());
}
