use globset::GlobSet;
use serde::Deserialize;

use super::{GlobOptions, build_globs, include_or_default};
use crate::CheckError;
use crate::comment::Markers;

#[derive(Debug, Deserialize)]
pub(super) struct CommentFile {
    #[serde(default)]
    include: Vec<String>,

    #[serde(default, alias = "line_markers")]
    line: Vec<String>,

    #[serde(default, alias = "block_markers")]
    block: Vec<(String, String)>,
}

#[derive(Clone, Debug)]
pub(super) struct CommentRule {
    pub(super) include: GlobSet,
    pub(super) markers: Markers,
}

impl CommentFile {
    pub(super) fn new(include: &[&str], line: &[&str], block: &[(&str, &str)]) -> Self {
        Self {
            include: include.iter().map(|value| (*value).to_string()).collect(),
            line: line.iter().map(|value| (*value).to_string()).collect(),
            block: block
                .iter()
                .map(|(open, close)| ((*open).to_string(), (*close).to_string()))
                .collect(),
        }
    }

    pub(super) fn into_rule(self, globs: GlobOptions) -> Result<CommentRule, CheckError> {
        let include = include_or_default(self.include);
        Ok(CommentRule {
            include: build_globs(&include, globs)?,
            markers: Markers {
                lines: self.line,
                blocks: self.block,
            },
        })
    }
}

pub(super) fn default_comments() -> Vec<CommentFile> {
    vec![
        CommentFile::new(&["**/*.rs"], &["//"], &[("/*", "*/")]),
        CommentFile::new(
            &[
                "**/*.js", "**/*.jsx", "**/*.ts", "**/*.tsx", "**/*.mjs", "**/*.cjs", "**/*.mts",
                "**/*.cts",
            ],
            &["//"],
            &[("/*", "*/")],
        ),
        CommentFile::new(
            &["**/*.json", "**/*.jsonc", "**/*.json5"],
            &["//"],
            &[("/*", "*/")],
        ),
        CommentFile::new(&["**/*.yaml", "**/*.yml"], &["#"], &[]),
        CommentFile::new(&["**/*.toml"], &["#"], &[]),
        CommentFile::new(&["**/*.properties"], &["#", "!"], &[]),
        CommentFile::new(&["**/.*ignore"], &["#"], &[]),
        CommentFile::new(&["**/*.html", "**/*.htm"], &[], &[("<!--", "-->")]),
    ]
}
