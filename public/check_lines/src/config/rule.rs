use globset::{GlobBuilder, GlobSet, GlobSetBuilder};
use serde::Deserialize;

use crate::CheckError;

use super::include_or_default;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ListCount {
    pub enabled: bool,
    pub min: usize,
    pub max: usize,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct GlobOptions {
    pub(super) nested: bool,
    pub(super) case_insensitive: bool,
}

pub(super) fn build_globs(
    patterns: &[String],
    options: GlobOptions,
) -> Result<GlobSet, CheckError> {
    let mut builder = GlobSetBuilder::new();
    for pattern in patterns {
        let pattern = if options.nested && !pattern.starts_with("**") && !pattern.starts_with('/') {
            format!("**/{pattern}")
        } else {
            pattern.to_string()
        };
        let glob = GlobBuilder::new(&pattern)
            .literal_separator(true)
            .case_insensitive(options.case_insensitive)
            .build()
            .map_err(|source| CheckError::Glob {
                pattern: pattern.clone(),
                source,
            })?;
        builder.add(glob);
    }
    builder.build().map_err(|source| CheckError::Glob {
        pattern: patterns.join(", "),
        source,
    })
}

#[derive(Debug, Deserialize)]
pub(super) struct RuleFile {
    pub(super) name: Option<String>,

    #[serde(default)]
    pub(super) include: Vec<String>,

    #[serde(default)]
    pub(super) exclude: Vec<String>,

    pub(super) width: Option<usize>,
    pub(super) count: Option<usize>,

    #[serde(alias = "title_width")]
    pub(super) title: Option<usize>,

    #[serde(alias = "list_width")]
    pub(super) list: Option<usize>,

    #[serde(alias = "ordered_list_count")]
    pub(super) ordered_list: Option<bool>,
    pub(super) ordered_list_min: Option<usize>,
    pub(super) ordered_list_max: Option<usize>,

    #[serde(alias = "unordered_list_count")]
    pub(super) unordered_list: Option<bool>,
    pub(super) unordered_list_min: Option<usize>,
    pub(super) unordered_list_max: Option<usize>,
}

#[derive(Clone, Debug)]
pub struct Rule {
    pub name: String,
    pub width: usize,
    pub count: usize,
    pub title: usize,
    pub list: usize,
    pub ordered: ListCount,
    pub unordered: ListCount,
    include: GlobSet,
    exclude: GlobSet,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct RuleDefaults {
    pub(super) width: usize,
    pub(super) count: usize,
    pub(super) title: usize,
    pub(super) list: usize,
    pub(super) ordered: ListCount,
    pub(super) unordered: ListCount,
}

impl RuleFile {
    pub(super) fn into_rule(
        self,
        defaults: &RuleDefaults,
        index: usize,
        global_exclude: &[String],
        globs: GlobOptions,
    ) -> Result<Rule, CheckError> {
        let include = include_or_default(self.include);
        let exclude = global_exclude
            .iter()
            .chain(self.exclude.iter())
            .cloned()
            .collect::<Vec<_>>();
        Ok(Rule {
            name: self.name.unwrap_or_else(|| format!("config {}", index + 1)),
            width: self.width.unwrap_or(defaults.width),
            count: self.count.unwrap_or(defaults.count),
            title: self.title.unwrap_or(defaults.title),
            list: self.list.unwrap_or(defaults.list),
            ordered: ListCount {
                enabled: self.ordered_list.unwrap_or(defaults.ordered.enabled),
                min: self.ordered_list_min.unwrap_or(defaults.ordered.min),
                max: self.ordered_list_max.unwrap_or(defaults.ordered.max),
            },
            unordered: ListCount {
                enabled: self.unordered_list.unwrap_or(defaults.unordered.enabled),
                min: self.unordered_list_min.unwrap_or(defaults.unordered.min),
                max: self.unordered_list_max.unwrap_or(defaults.unordered.max),
            },
            include: build_globs(&include, globs)?,
            exclude: build_globs(&exclude, globs)?,
        })
    }
}

impl Rule {
    pub(super) fn matches(&self, relative: &str) -> bool {
        !self.exclude.is_match(relative) && self.include.is_match(relative)
    }
}
