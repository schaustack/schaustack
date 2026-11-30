use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use globset::{GlobBuilder, GlobSet, GlobSetBuilder};
use serde::Deserialize;

use crate::CheckError;
use crate::comment::{self, Markers};
use comments::{CommentFile, CommentRule, default_comments};

mod comments;

pub const CONFIG_FILE: &str = ".lines.toml";
pub const DEFAULT_WIDTH: usize = 100;
pub const DEFAULT_COUNT: usize = 300;
pub const DEFAULT_TITLE_WIDTH: usize = 65;
pub const DEFAULT_LIST_WIDTH: usize = 80;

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

    #[serde(default)]
    exclude: Vec<String>,

    #[serde(default, alias = "configs")]
    config: Vec<RuleFile>,

    #[serde(default)]
    comments: Vec<CommentFile>,
}

#[derive(Debug, Deserialize)]
struct RuleFile {
    name: Option<String>,

    #[serde(default)]
    include: Vec<String>,

    #[serde(default)]
    exclude: Vec<String>,

    width: Option<usize>,
    count: Option<usize>,

    #[serde(alias = "title_width")]
    title: Option<usize>,

    #[serde(alias = "list_width")]
    list: Option<usize>,
}

#[derive(Clone, Debug)]
pub struct Rule {
    pub name: String,
    pub width: usize,
    pub count: usize,
    pub title: usize,
    pub list: usize,
    include: GlobSet,
    exclude: GlobSet,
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
            exclude,
            config,
            comments,
        } = self;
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
            }
            .into_rule(width, count, title, list, 0, &exclude)?;
            return Ok(Config {
                rules: vec![rule],
                comments,
            });
        }
        let mut rules = Vec::with_capacity(config.len());
        for (index, rule) in config.into_iter().enumerate() {
            rules.push(rule.into_rule(width, count, title, list, index, &exclude)?);
        }
        Ok(Config { rules, comments })
    }
}

impl RuleFile {
    fn into_rule(
        self,
        default_width: usize,
        default_count: usize,
        default_title: usize,
        default_list: usize,
        index: usize,
        global_exclude: &[String],
    ) -> Result<Rule, CheckError> {
        let include = include_or_default(self.include);
        let exclude = global_exclude
            .iter()
            .chain(self.exclude.iter())
            .cloned()
            .collect::<Vec<_>>();
        Ok(Rule {
            name: self.name.unwrap_or_else(|| format!("config {}", index + 1)),
            width: self.width.unwrap_or(default_width),
            count: self.count.unwrap_or(default_count),
            title: self.title.unwrap_or(default_title),
            list: self.list.unwrap_or(default_list),
            include: build_globs(&include)?,
            exclude: build_globs(&exclude)?,
        })
    }
}

impl Rule {
    fn matches(&self, relative: &str) -> bool {
        !self.exclude.is_match(relative) && self.include.is_match(relative)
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

#[cfg(test)]
mod tests;
