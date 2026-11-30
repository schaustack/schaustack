use super::{Issue, issues};
use crate::comment::Markers;
use crate::report::IssueKind;

fn kinds(issues: &[Issue]) -> Vec<(u32, IssueKind, u32)> {
    issues
        .iter()
        .map(|issue| (issue.line.unwrap(), issue.kind, issue.actual))
        .collect()
}

fn slash() -> Markers {
    Markers::new(&["//"], &[("/*", "*/")])
}

fn hash() -> Markers {
    Markers::new(&["#"], &[])
}

fn html() -> Markers {
    Markers::new(&[], &[("<!--", "-->")])
}

#[test]
fn markdown_checks_titles_and_subtitles() {
    let source = "# A long title\n\n## A long subtitle\n";
    let found = issues(source, "README.md", &Markers::markdown(), 10, 80);
    assert_eq!(
        kinds(&found),
        vec![(1, IssueKind::Title, 12), (3, IssueKind::Title, 15)]
    );
}

#[test]
fn markdown_checks_list_item_content_width() {
    let source = "- short\n* a list item that is long\n1. ordered item long\n";
    let found = issues(source, "README.md", &Markers::markdown(), 65, 10);
    assert_eq!(
        kinds(&found),
        vec![(2, IssueKind::List, 24), (3, IssueKind::List, 17)]
    );
}

#[test]
fn markdown_skips_fenced_code_blocks() {
    let source = "# visible\n```md\n# hidden heading\n- hidden list item\n```\n";
    let found = issues(source, "README.md", &Markers::markdown(), 5, 5);
    assert_eq!(kinds(&found), vec![(1, IssueKind::Title, 7)]);
}

#[test]
fn rust_doc_comments_are_checked_as_markdown() {
    let source = "/// # A long title\n/// - a long list item\n//! ## A long subtitle\n";
    let found = issues(source, "lib.rs", &slash(), 10, 10);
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
    let found = issues(source, "app.ts", &slash(), 10, 10);
    assert_eq!(
        kinds(&found),
        vec![(1, IssueKind::Title, 12), (2, IssueKind::List, 16)]
    );
}

#[test]
fn block_comments_strip_decoration() {
    let source = "/**\n * # A long title\n * - a long list item\n */\n";
    let found = issues(source, "lib.rs", &slash(), 10, 10);
    assert_eq!(
        kinds(&found),
        vec![(2, IssueKind::Title, 12), (3, IssueKind::List, 16)]
    );
}

#[test]
fn html_comments_are_checked() {
    let source = "<!--\n# A long title\n- a long list item\n-->\n";
    let found = issues(source, "page.html", &html(), 10, 10);
    assert_eq!(
        kinds(&found),
        vec![(2, IssueKind::Title, 12), (3, IssueKind::List, 16)]
    );
}

#[test]
fn hash_comments_strip_the_comment_marker() {
    let source = "# # A long title\n# - a long list item\n";
    let found = issues(source, "script.py", &hash(), 10, 10);
    assert_eq!(
        kinds(&found),
        vec![(1, IssueKind::Title, 12), (2, IssueKind::List, 16)]
    );
}

#[test]
fn closing_hashes_do_not_count_toward_title_width() {
    let found = issues("## Title ##\n", "README.md", &Markers::markdown(), 5, 80);
    assert!(found.is_empty());
}

#[test]
fn trailing_code_comment_is_not_a_doc_line() {
    let found = issues(
        "let value = 1; // # A long title\n",
        "app.ts",
        &slash(),
        5,
        80,
    );
    assert!(found.is_empty());
}
