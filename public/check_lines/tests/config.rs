use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use check_lines::{CheckOptions, CheckReport, FileReport, IssueKind, check};

static COUNTER: AtomicU64 = AtomicU64::new(0);

struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Self {
        let unique = format!(
            "check_lines-config-{}-{}",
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

fn report(config: Option<&str>, files: &[(&str, &str)]) -> CheckReport {
    let temp = TempDir::new();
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

#[test]
fn default_config_checks_every_file() {
    let found = report(
        None,
        &[("src/lib.rs", "fn main() {}\n"), ("README.md", "# Title\n")],
    );
    let paths = found
        .checked
        .iter()
        .map(|file| file.path.as_str())
        .collect::<Vec<_>>();
    assert!(paths.contains(&"src/lib.rs"));
    assert!(paths.contains(&"README.md"));
}

#[test]
fn global_excludes_apply_to_every_rule() {
    let config = r#"
exclude = ["**/*.lock"]

[[config]]
name = "all"
include = ["**/*"]
"#;
    let found = report(
        Some(config),
        &[("src/lib.rs", "fn main() {}\n"), ("generated.lock", "x\n")],
    );
    let paths = found
        .checked
        .iter()
        .map(|file| file.path.as_str())
        .collect::<Vec<_>>();
    assert!(paths.contains(&"src/lib.rs"));
    assert!(!paths.contains(&"generated.lock"));
}

#[test]
fn first_matching_rule_wins_and_globs_match_nested_and_root_files() {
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
    let found = report(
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

#[test]
fn patterns_match_at_any_depth_and_ignore_case_by_default() {
    let config = r#"
[[config]]
name = "readme"
include = ["readme.md"]

[[config]]
name = "all"
include = ["*"]
"#;
    let found = report(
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
fn nested_matching_can_be_disabled() {
    let config = r#"
nested = false

[[config]]
name = "readme"
include = ["readme.md"]

[[config]]
name = "all"
include = ["**/*"]
"#;
    let found = report(
        Some(config),
        &[("readme.md", "a line\n"), ("docs/readme.md", "a line\n")],
    );
    assert_eq!(file(&found, "readme.md").rule, "readme");
    assert_eq!(file(&found, "docs/readme.md").rule, "all");
}

#[test]
fn case_insensitive_matching_can_be_disabled() {
    let config = r#"
case_insensitive = false

[[config]]
name = "readme"
include = ["readme.md"]

[[config]]
name = "all"
include = ["**/*"]
"#;
    let found = report(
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
fn default_comment_markers_cover_common_file_types() {
    let config = "title = 10\nordered_list = false\nunordered_list = false\n";
    let found = report(
        Some(config),
        &[
            ("lib.rs", "/// # A long title\n"),
            ("app.ts", "// # A long title\n"),
            ("package.json", "// # A long title\n"),
            ("config.yaml", "# # A long title\n"),
            ("Cargo.toml", "# # A long title\n"),
            ("app.properties", "# # A long title\n"),
            (".gitignore", "# # A long title\n"),
            ("page.html", "<!--\n# A long title\n-->\n"),
        ],
    );
    for path in [
        "lib.rs",
        "app.ts",
        "package.json",
        "config.yaml",
        "Cargo.toml",
        "app.properties",
        ".gitignore",
        "page.html",
    ] {
        assert!(
            has_issue(&found, path, IssueKind::Title),
            "missing title issue for {path}"
        );
    }
}

#[test]
fn custom_comment_markers_extend_or_override_defaults() {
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
    let found = report(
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

#[test]
fn markdown_reads_directives_from_html_comments() {
    let config = "width = 10\nordered_list = false\nunordered_list = false\n";
    let source = "<!-- width: 120 -->\nthis line is longer than ten characters\n";
    let found = report(Some(config), &[("README.md", source)]);
    assert!(!has_issue(&found, "README.md", IssueKind::Width));
}
