use std::path::PathBuf;

use contrib_guides::{is_relative_target, rewrite_links};

fn root() -> PathBuf {
    std::env::temp_dir().join("contrib-guides-links")
}

fn contents() -> PathBuf {
    PathBuf::from("public/contrib_guides/contents")
}

#[test]
fn rewrites_outward_links() {
    let root = root();
    let out_path = root.join(".contrib").join("ai.md");
    let content = "See [AGENTS](../../../AGENTS.md) and [node](node.md).";
    let rewritten = rewrite_links(content, &out_path, &root, &contents());

    assert_eq!(rewritten, "See [AGENTS](../AGENTS.md) and [node](node.md).");
}

#[test]
fn rewrites_for_a_nested_output() {
    let root = root();
    let out_path = root.join("docs").join("guides").join("tone.md");
    let content = "See [CONTRIBUTING](../../../CONTRIBUTING.md).";
    let rewritten = rewrite_links(content, &out_path, &root, &contents());

    assert_eq!(rewritten, "See [CONTRIBUTING](../../CONTRIBUTING.md).");
}

#[test]
fn rewrites_for_a_builtin_output() {
    let root = root();
    let out_path = root.join(".contrib").join("builtin").join("ai.md");
    let content = "See [AGENTS](../../../AGENTS.md).";
    let rewritten = rewrite_links(content, &out_path, &root, &contents());

    assert_eq!(rewritten, "See [AGENTS](../../AGENTS.md).");
}

#[test]
fn keeps_external_link_targets() {
    let root = root();
    let out_path = root.join(".contrib").join("index.md");
    let content = "See [site](https://example.com) and [top](#top).";
    let rewritten = rewrite_links(content, &out_path, &root, &contents());

    assert_eq!(rewritten, content);
}

#[test]
fn detects_relative_targets() {
    assert!(is_relative_target("node.md"));
    assert!(!is_relative_target("#top"));
    assert!(!is_relative_target("/AGENTS.md"));
    assert!(!is_relative_target("https://example.com"));
}
