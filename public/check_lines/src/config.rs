use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use globset::{GlobBuilder, GlobSet, GlobSetBuilder};
use serde::Deserialize;

use crate::CheckError;
use crate::comment::{self, Markers};
use comments::{CommentFile, CommentRule, default_comments};
use rule::{RuleDefaults, RuleFile};

mod comments;
mod rule;

pub use rule::{ListCount, Rule};

pub const CONFIG_FILE: &str = ".lines.toml";
pub const DEFAULT_WIDTH: usize = 100;
pub const DEFAULT_COUNT: usize = 300;
pub const DEFAULT_TITLE_WIDTH: usize = 65;
pub const DEFAULT_LIST_WIDTH: usize = 80;
pub const DEFAULT_LIST_MIN: usize = 3;
pub const DEFAULT_LIST_MAX: usize = 9;

const DEFAULT_INCLUDE: &[&str] = &["**/*"];

#[derive(Debug, Deserialize)]
struct ConfigFile {
    #[serde(default = "default_width")]
    width: usize,

    #[serde(default = "default_count")]
    count: usize,

    #[serde(default = "default_title_width", alias = "title_width")]
    title: usize,

    #[serde(default = "default_list_width", alias = "list_width")]
    list: usize,

    #[serde(default = "default_true", alias = "ordered_list_count")]
    ordered_list: bool,

    #[serde(default = "default_list_min")]
    ordered_list_min: usize,

    #[serde(default = "default_list_max")]
    ordered_list_max: usize,

    #[serde(default, alias = "unordered_list_count")]
    unordered_list: bool,

    #[serde(default = "default_list_min")]
    unordered_list_min: usize,

    #[serde(default = "default_list_max")]
    unordered_list_max: usize,

    #[serde(default)]
    exclude: Vec<String>,

    #[serde(default, alias = "configs")]
    config: Vec<RuleFile>,

    #[serde(default)]
    comments: Vec<CommentFile>,
}

#[derive(Clone, Debug)]
pub struct Config {
    pub rules: Vec<Rule>,
    comments: Vec<CommentRule>,
}

impl Config {
    pub fn load(root: &Path, explicit: Option<&Path>) -> Result<Self, CheckError> {
        let explicit = explicit.map(|path| {
            if path.is_absolute() {
                path.to_path_buf()
            } else {
                root.join(path)
            }
        });
        let path = explicit.clone().unwrap_or_else(|| root.join(CONFIG_FILE));
        let source = match fs::read_to_string(&path) {
            Ok(source) => source,
            Err(error) if error.kind() == io::ErrorKind::NotFound && explicit.is_none() => {
                return Self::defaults();
            }
            Err(source) => return Err(CheckError::ConfigRead { path, source }),
        };
        let file: ConfigFile =
            toml::from_str(&source).map_err(|source| CheckError::ConfigParse { path, source })?;
        file.into_config()
    }

    pub fn defaults() -> Result<Self, CheckError> {
        ConfigFile {
            width: DEFAULT_WIDTH,
            count: DEFAULT_COUNT,
            title: DEFAULT_TITLE_WIDTH,
            list: DEFAULT_LIST_WIDTH,
            ordered_list: true,
            ordered_list_min: DEFAULT_LIST_MIN,
            ordered_list_max: DEFAULT_LIST_MAX,
            unordered_list: false,
            unordered_list_min: DEFAULT_LIST_MIN,
            unordered_list_max: DEFAULT_LIST_MAX,
            exclude: Vec::new(),
            config: Vec::new(),
            comments: Vec::new(),
        }
        .into_config()
    }

    pub fn rule_for(&self, relative: &str) -> Option<&Rule> {
        self.rules.iter().find(|rule| rule.matches(relative))
    }

    pub(crate) fn markers_for(&self, relative: &str) -> Markers {
        if comment::is_markdown(relative) {
            return Markers::markdown();
        }
        self.comments
            .iter()
            .find(|rule| rule.include.is_match(relative))
            .map(|rule| rule.markers.clone())
            .unwrap_or_default()
    }
}

impl ConfigFile {
    fn into_config(self) -> Result<Config, CheckError> {
        let ConfigFile {
            width,
            count,
            title,
            list,
            ordered_list,
            ordered_list_min,
            ordered_list_max,
            unordered_list,
            unordered_list_min,
            unordered_list_max,
            exclude,
            config,
            comments,
        } = self;
        let defaults = RuleDefaults {
            width,
            count,
            title,
            list,
            ordered: ListCount {
                enabled: ordered_list,
                min: ordered_list_min,
                max: ordered_list_max,
            },
            unordered: ListCount {
                enabled: unordered_list,
                min: unordered_list_min,
                max: unordered_list_max,
            },
        };
        let comments = comments
            .into_iter()
            .chain(default_comments())
            .map(CommentFile::into_rule)
            .collect::<Result<Vec<_>, _>>()?;
        if config.is_empty() {
            let rule = RuleFile {
                name: Some("default".to_string()),
                include: Vec::new(),
                exclude: Vec::new(),
                width: None,
                count: None,
                title: None,
                list: None,
                ordered_list: None,
                ordered_list_min: None,
                ordered_list_max: None,
                unordered_list: None,
                unordered_list_min: None,
                unordered_list_max: None,
            }
            .into_rule(&defaults, 0, &exclude)?;
            return Ok(Config {
                rules: vec![rule],
                comments,
            });
        }
        let mut rules = Vec::with_capacity(config.len());
        for (index, rule) in config.into_iter().enumerate() {
            rules.push(rule.into_rule(&defaults, index, &exclude)?);
        }
        Ok(Config { rules, comments })
    }
}

fn include_or_default(include: Vec<String>) -> Vec<String> {
    if include.is_empty() {
        DEFAULT_INCLUDE
            .iter()
            .map(|value| value.to_string())
            .collect()
    } else {
        include
    }
}

fn build_globs(patterns: &[String]) -> Result<GlobSet, CheckError> {
    let mut builder = GlobSetBuilder::new();
    for pattern in patterns {
        let glob = GlobBuilder::new(pattern)
            .literal_separator(true)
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

fn default_width() -> usize {
    DEFAULT_WIDTH
}

fn default_count() -> usize {
    DEFAULT_COUNT
}

fn default_title_width() -> usize {
    DEFAULT_TITLE_WIDTH
}

fn default_list_width() -> usize {
    DEFAULT_LIST_WIDTH
}

fn default_true() -> bool {
    true
}

fn default_list_min() -> usize {
    DEFAULT_LIST_MIN
}

fn default_list_max() -> usize {
    DEFAULT_LIST_MAX
}

pub fn resolve_root(explicit: Option<&Path>) -> Result<PathBuf, CheckError> {
    if let Some(path) = explicit {
        return fs::canonicalize(path).map_err(|source| CheckError::Root {
            path: path.to_path_buf(),
            source,
        });
    }
    let current = std::env::current_dir().map_err(|source| CheckError::Root {
        path: PathBuf::from("."),
        source,
    })?;
    for dir in current.ancestors() {
        if dir.join(CONFIG_FILE).is_file() {
            return fs::canonicalize(dir).map_err(|source| CheckError::Root {
                path: dir.to_path_buf(),
                source,
            });
        }
    }
    fs::canonicalize(&current).map_err(|source| CheckError::Root {
        path: current,
        source,
    })
}
