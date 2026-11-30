use super::{
    CommentFile, Config, DEFAULT_COUNT, DEFAULT_LIST_WIDTH, DEFAULT_TITLE_WIDTH, DEFAULT_WIDTH,
    RuleFile, build_globs,
};

#[test]
fn empty_config_checks_every_file() {
    let config = Config::defaults().unwrap();
    assert_eq!(config.rules.len(), 1);
    assert_eq!(config.rules[0].width, DEFAULT_WIDTH);
    assert_eq!(config.rules[0].count, DEFAULT_COUNT);
    assert_eq!(config.rules[0].title, DEFAULT_TITLE_WIDTH);
    assert_eq!(config.rules[0].list, DEFAULT_LIST_WIDTH);
    assert!(config.rule_for("src/lib.rs").is_some());
    assert!(config.rule_for("README.md").is_some());
}

#[test]
fn global_excludes_apply_to_every_rule() {
    let file = super::ConfigFile {
        width: DEFAULT_WIDTH,
        count: DEFAULT_COUNT,
        title: DEFAULT_TITLE_WIDTH,
        list: DEFAULT_LIST_WIDTH,
        exclude: vec!["**/*.lock".to_string()],
        config: vec![RuleFile {
            name: Some("all".to_string()),
            include: Vec::new(),
            exclude: Vec::new(),
            width: None,
            count: None,
            title: None,
            list: None,
        }],
        comments: Vec::new(),
    };
    let config = file.into_config().unwrap();
    assert!(config.rule_for("src/lib.rs").is_some());
    assert!(config.rule_for("Cargo.lock").is_none());
}

#[test]
fn config_uses_first_matching_rule() {
    let config = Config {
        rules: vec![
            RuleFile {
                name: Some("rust".to_string()),
                include: vec!["**/*.rs".to_string()],
                exclude: Vec::new(),
                width: Some(80),
                count: None,
                title: Some(50),
                list: Some(70),
            }
            .into_rule(
                DEFAULT_WIDTH,
                DEFAULT_COUNT,
                DEFAULT_TITLE_WIDTH,
                DEFAULT_LIST_WIDTH,
                0,
                &[],
            )
            .unwrap(),
            RuleFile {
                name: Some("all".to_string()),
                include: vec!["**/*".to_string()],
                exclude: Vec::new(),
                width: None,
                count: None,
                title: None,
                list: None,
            }
            .into_rule(
                DEFAULT_WIDTH,
                DEFAULT_COUNT,
                DEFAULT_TITLE_WIDTH,
                DEFAULT_LIST_WIDTH,
                1,
                &[],
            )
            .unwrap(),
        ],
        comments: Vec::new(),
    };
    let rule = config.rule_for("src/lib.rs").unwrap();
    assert_eq!(rule.name, "rust");
    assert_eq!(rule.width, 80);
    assert_eq!(rule.count, DEFAULT_COUNT);
    assert_eq!(rule.title, 50);
    assert_eq!(rule.list, 70);
}

#[test]
fn globs_match_nested_and_root_files() {
    let globs = build_globs(&["**/*.rs".to_string()]).unwrap();
    assert!(globs.is_match("src/lib.rs"));
    assert!(globs.is_match("lib.rs"));
    assert!(!globs.is_match("src/lib.ts"));
}

#[test]
fn default_comment_markers_cover_common_file_types() {
    let config = Config::defaults().unwrap();
    assert_eq!(config.markers_for("lib.rs").lines, vec!["//"]);
    assert_eq!(config.markers_for("app.ts").blocks[0].0, "/*");
    assert_eq!(config.markers_for("package.json").lines, vec!["//"]);
    assert_eq!(config.markers_for("config.yaml").lines, vec!["#"]);
    assert_eq!(config.markers_for("Cargo.toml").lines, vec!["#"]);
    assert_eq!(config.markers_for("app.properties").lines, vec!["#", "!"]);
    assert_eq!(config.markers_for(".gitignore").lines, vec!["#"]);
    assert_eq!(config.markers_for("page.html").blocks[0].0, "<!--");
    assert!(config.markers_for("script.py").lines.is_empty());
}

#[test]
fn custom_comment_markers_extend_or_override_defaults() {
    let file = super::ConfigFile {
        width: DEFAULT_WIDTH,
        count: DEFAULT_COUNT,
        title: DEFAULT_TITLE_WIDTH,
        list: DEFAULT_LIST_WIDTH,
        exclude: Vec::new(),
        config: Vec::new(),
        comments: vec![
            CommentFile::new(&["**/*.py"], &["#"], &[]),
            CommentFile::new(&["**/*.rs"], &["#"], &[]),
        ],
    };
    let config = file.into_config().unwrap();
    assert_eq!(config.markers_for("script.py").lines, vec!["#"]);
    assert_eq!(config.markers_for("lib.rs").lines, vec!["#"]);
    assert_eq!(config.markers_for("app.ts").lines, vec!["//"]);
}

#[test]
fn markdown_uses_html_comment_markers() {
    let config = Config::defaults().unwrap();
    let markers = config.markers_for("README.md");
    assert!(markers.lines.is_empty());
    assert_eq!(markers.blocks[0].0, "<!--");
}

#[test]
fn parses_comment_marker_config() {
    let source = r##"
[[comments]]
include = ["**/*.py"]
line = ["#"]
block = [["'''", "'''"]]
"##;
    let file: super::ConfigFile = toml::from_str(source).unwrap();
    let config = file.into_config().unwrap();
    let markers = config.markers_for("script.py");
    assert_eq!(markers.lines, vec!["#"]);
    assert_eq!(markers.blocks, vec![("'''".to_string(), "'''".to_string())]);
}
