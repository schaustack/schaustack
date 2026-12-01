mod common;

use check_lines::{Issue, IssueKind};

use common::check_report;

fn issues(config: Option<&str>, path: &str, source: &str) -> Vec<Issue> {
    check_report(config, &[(path, source)])
        .checked
        .into_iter()
        .find(|file| file.path == path)
        .unwrap()
        .issues
}

#[test]
fn reports_short_ordered_list() {
    let found = issues(None, "README.md", "1. one\n2. two\n");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].kind, IssueKind::OrderedListCount);
    assert_eq!(found[0].line, Some(1));
    assert_eq!(found[0].actual, 2);
    assert_eq!(found[0].limit, 3);
}

#[test]
fn accepts_ordered_list_in_range() {
    let found = issues(None, "README.md", "1. one\n2. two\n3. three\n");
    assert!(found.is_empty());
}

#[test]
fn reports_long_ordered_list() {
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
fn skips_unordered_list_by_default() {
    let found = issues(None, "README.md", "- one\n- two\n");
    assert!(found.is_empty());
}

#[test]
fn checks_enabled_unordered_list() {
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
fn disables_ordered_list() {
    let found = issues(
        Some("ordered_list = false\n"),
        "README.md",
        "1. one\n2. two\n",
    );
    assert!(found.is_empty());
}

#[test]
fn accepts_list_count_alias() {
    let found = issues(
        Some("ordered_list_count = false\n"),
        "README.md",
        "1. one\n2. two\n",
    );
    assert!(found.is_empty());
}

/// Custom bounds replace the default ordered-list range.
///
/// The same config first accepts a list that fits the custom range, then
/// rejects one item past its maximum, so both sides of the range are proven
/// instead of only the failure path.
#[test]
fn applies_custom_bounds() {
    let config = "ordered_list_min = 1\nordered_list_max = 2\n";
    let inside = issues(Some(config), "README.md", "1. one\n2. two\n");
    assert!(inside.is_empty());
    let found = issues(Some(config), "README.md", "1. one\n2. two\n3. three\n");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].actual, 3);
    assert_eq!(found[0].limit, 2);
}

/// A matching rule can override the global list bounds.
///
/// The rule includes only markdown and sets a tighter range than the
/// defaults, so a two-item list passes here only when the rule config is
/// applied instead of the global bounds.
#[test]
fn applies_rule_bounds() {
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

/// Wrapped, blank, and nested lines stay in one ordered list.
///
/// The source mixes continuation lines, a blank line between items, and a
/// nested list. Counting each visual group separately would fall below the
/// default minimum, so a pass proves the parser joins them into one list.
#[test]
fn keeps_wrapped_list_together() {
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
fn skips_fenced_code() {
    let source = "1. one\n2. two\n3. three\n\n```md\n1. hidden\n2. hidden\n```\n";
    let found = issues(None, "README.md", source);
    assert!(found.is_empty());
}

#[test]
fn counts_comment_lists() {
    let found = issues(None, "lib.rs", "/// 1. one\n/// 2. two\n");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].kind, IssueKind::OrderedListCount);
    assert_eq!(found[0].actual, 2);
    assert_eq!(found[0].limit, 3);
}
