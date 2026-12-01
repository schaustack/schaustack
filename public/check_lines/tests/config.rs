mod common;

use check_lines::{CheckReport, FileReport, IssueKind};

use common::check_report;

fn file<'a>(report: &'a CheckReport, path: &str) -> &'a FileReport {
    report
        .checked
        .iter()
        .find(|file| file.path == path)
        .unwrap()
}

fn has_issue(report: &CheckReport, path: &str, kind: IssueKind) -> bool {
    file(report, path)
        .issues
        .iter()
        .any(|issue| issue.kind == kind)
}

fn checked_paths(report: &CheckReport) -> Vec<&str> {
    report
        .checked
        .iter()
        .map(|file| file.path.as_str())
        .collect()
}

#[test]
fn checks_all_files_by_default() {
    let found = check_report(
        None,
        &[("src/lib.rs", "fn main() {}\n"), ("README.md", "# Title\n")],
    );
    let paths = checked_paths(&found);
    assert!(paths.contains(&"src/lib.rs"));
    assert!(paths.contains(&"README.md"));
}

#[test]
fn applies_global_excludes() {
    let config = r#"
exclude = ["**/*.lock"]

[[config]]
name = "all"
include = ["**/*"]
"#;
    let found = check_report(
        Some(config),
        &[("src/lib.rs", "fn main() {}\n"), ("generated.lock", "x\n")],
    );
    let paths = checked_paths(&found);
    assert!(paths.contains(&"src/lib.rs"));
    assert!(!paths.contains(&"generated.lock"));
}

/// The first matching rule wins for nested and root files alike.
///
/// Both `**/*.rs` and `**/*` match Rust files, so the Rust rule must win at
/// the root and inside `src`. A TypeScript file still falls through to the
/// catch-all rule with its wider limit.
#[test]
fn prefers_first_matching_rule() {
    let config = r#"
[[config]]
name = "rust"
include = ["**/*.rs"]
width = 10

[[config]]
name = "all"
include = ["**/*"]
"#;
    let long = "fn main() { let value = 1; }\n";
    let found = check_report(
        Some(config),
        &[("src/lib.rs", long), ("lib.rs", long), ("src/app.ts", long)],
    );
    for path in ["src/lib.rs", "lib.rs"] {
        let checked = file(&found, path);
        assert_eq!(checked.rule, "rust");
        assert_eq!(checked.width_limit, 10);
        assert!(has_issue(&found, path, IssueKind::Width));
    }
    let typescript = file(&found, "src/app.ts");
    assert_eq!(typescript.rule, "all");
    assert_eq!(typescript.width_limit, 100);
}

/// Globs match at any depth and ignore case by default.
///
/// `readme.md` must match both the root and `docs/` copies under different
/// casing, while the catch-all rule still handles unrelated source files.
#[test]
fn matches_any_depth_and_case() {
    let config = r#"
[[config]]
name = "readme"
include = ["readme.md"]

[[config]]
name = "all"
include = ["*"]
"#;
    let found = check_report(
        Some(config),
        &[
            ("README.md", "a line\n"),
            ("docs/Readme.md", "a line\n"),
            ("src/lib.rs", "fn main() {}\n"),
        ],
    );
    for path in ["README.md", "docs/Readme.md"] {
        assert_eq!(file(&found, path).rule, "readme");
    }
    assert_eq!(file(&found, "src/lib.rs").rule, "all");
}

#[test]
fn disables_nested_matching() {
    let config = r#"
nested = false

[[config]]
name = "readme"
include = ["readme.md"]

[[config]]
name = "all"
include = ["**/*"]
"#;
    let found = check_report(
        Some(config),
        &[("readme.md", "a line\n"), ("docs/readme.md", "a line\n")],
    );
    assert_eq!(file(&found, "readme.md").rule, "readme");
    assert_eq!(file(&found, "docs/readme.md").rule, "all");
}

#[test]
fn disables_case_matching() {
    let config = r#"
case_insensitive = false

[[config]]
name = "readme"
include = ["readme.md"]

[[config]]
name = "all"
include = ["**/*"]
"#;
    let found = check_report(
        Some(config),
        &[
            ("other/readme.md", "a line\n"),
            ("docs/README.md", "a line\n"),
        ],
    );
    assert_eq!(file(&found, "other/readme.md").rule, "readme");
    assert_eq!(file(&found, "docs/README.md").rule, "all");
}

#[test]
fn covers_default_markers() {
    let config = "title = 10\nordered_list = false\nunordered_list = false\n";
    let files = [
        ("lib.rs", "/// # A long title\n"),
        ("app.ts", "// # A long title\n"),
        ("package.json", "// # A long title\n"),
        ("config.yaml", "# # A long title\n"),
        ("Cargo.toml", "# # A long title\n"),
        ("app.properties", "# # A long title\n"),
        (".gitignore", "# # A long title\n"),
        ("page.html", "<!--\n# A long title\n-->\n"),
    ];
    let found = check_report(Some(config), &files);
    for (path, _) in files {
        assert!(
            has_issue(&found, path, IssueKind::Title),
            "missing title issue for {path}"
        );
    }
}

/// Custom comment markers add new types and override existing defaults.
///
/// Python gains `#` line comments, Rust switches from `///` to `#` for this
/// config, and TypeScript keeps its default `//` marker, so all three files
/// report the title issue with the effective marker set.
#[test]
fn extends_and_overrides_markers() {
    let config = r##"
title = 10
ordered_list = false
unordered_list = false

[[comments]]
include = ["**/*.py"]
line = ["#"]

[[comments]]
include = ["**/*.rs"]
line = ["#"]
"##;
    let source = "# # A long title\n";
    let found = check_report(
        Some(config),
        &[
            ("script.py", source),
            ("lib.rs", source),
            ("app.ts", "// # A long title\n"),
        ],
    );
    for path in ["script.py", "lib.rs", "app.ts"] {
        assert!(
            has_issue(&found, path, IssueKind::Title),
            "missing title issue for {path}"
        );
    }
}

/// Markdown reads width directives from HTML comments.
///
/// The directive raises the width to 120 before the long prose line is
/// measured, so no width issue is reported even though the config sets ten.
#[test]
fn reads_markdown_directives() {
    let config = "width = 10\nordered_list = false\nunordered_list = false\n";
    let source = "<!-- width: 120 -->\nthis line is longer than ten characters\n";
    let found = check_report(Some(config), &[("README.md", source)]);
    assert!(!has_issue(&found, "README.md", IssueKind::Width));
}
