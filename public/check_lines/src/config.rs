use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use globset::{GlobBuilder, GlobSet, GlobSetBuilder};
use serde::Deserialize;

use crate::CheckError;

pub const CONFIG_FILE: &str = ".lines.toml";
pub const DEFAULT_WIDTH: usize = 100;
pub const DEFAULT_COUNT: usize = 300;

const DEFAULT_INCLUDE: &[&str] = &["**/*"];

#[derive(Debug, Deserialize)]
struct ConfigFile {
    #[serde(default = "default_width")]
    width: usize,
    #[serde(default = "default_count")]
    count: usize,
    #[serde(default)]
    exclude: Vec<String>,
    #[serde(default, alias = "configs")]
    config: Vec<RuleFile>,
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
}

#[derive(Clone, Debug)]
pub struct Rule {
    pub name: String,
    pub width: usize,
    pub count: usize,
    include: GlobSet,
    exclude: GlobSet,
}

#[derive(Clone, Debug)]
pub struct Config {
    pub rules: Vec<Rule>,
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
            exclude: Vec::new(),
            config: Vec::new(),
        }
        .into_config()
    }

    pub fn rule_for(&self, relative: &str) -> Option<&Rule> {
        self.rules.iter().find(|rule| rule.matches(relative))
    }
}

impl ConfigFile {
    fn into_config(self) -> Result<Config, CheckError> {
        if self.config.is_empty() {
            let rule = RuleFile {
                name: Some("default".to_string()),
                include: Vec::new(),
                exclude: Vec::new(),
                width: None,
                count: None,
            }
            .into_rule(self.width, self.count, 0, &self.exclude)?;
            return Ok(Config { rules: vec![rule] });
        }
        let mut rules = Vec::with_capacity(self.config.len());
        for (index, rule) in self.config.into_iter().enumerate() {
            rules.push(rule.into_rule(self.width, self.count, index, &self.exclude)?);
        }
        Ok(Config { rules })
    }
}

impl RuleFile {
    fn into_rule(
        self,
        default_width: usize,
        default_count: usize,
        index: usize,
        global_exclude: &[String],
    ) -> Result<Rule, CheckError> {
        let include = if self.include.is_empty() {
            DEFAULT_INCLUDE
                .iter()
                .map(|value| value.to_string())
                .collect()
        } else {
            self.include
        };
        let exclude = global_exclude
            .iter()
            .chain(self.exclude.iter())
            .cloned()
            .collect::<Vec<_>>();
        Ok(Rule {
            name: self.name.unwrap_or_else(|| format!("config {}", index + 1)),
            width: self.width.unwrap_or(default_width),
            count: self.count.unwrap_or(default_count),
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
mod tests {
    use super::{Config, DEFAULT_COUNT, DEFAULT_WIDTH, RuleFile, build_globs};

    #[test]
    fn empty_config_checks_every_file() {
        let config = Config::defaults().unwrap();
        assert_eq!(config.rules.len(), 1);
        assert_eq!(config.rules[0].width, DEFAULT_WIDTH);
        assert_eq!(config.rules[0].count, DEFAULT_COUNT);
        assert!(config.rule_for("src/lib.rs").is_some());
        assert!(config.rule_for("README.md").is_some());
    }

    #[test]
    fn global_excludes_apply_to_every_rule() {
        let file = super::ConfigFile {
            width: DEFAULT_WIDTH,
            count: DEFAULT_COUNT,
            exclude: vec!["**/*.lock".to_string()],
            config: vec![RuleFile {
                name: Some("all".to_string()),
                include: Vec::new(),
                exclude: Vec::new(),
                width: None,
                count: None,
            }],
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
                }
                .into_rule(DEFAULT_WIDTH, DEFAULT_COUNT, 0, &[])
                .unwrap(),
                RuleFile {
                    name: Some("all".to_string()),
                    include: vec!["**/*".to_string()],
                    exclude: Vec::new(),
                    width: None,
                    count: None,
                }
                .into_rule(DEFAULT_WIDTH, DEFAULT_COUNT, 1, &[])
                .unwrap(),
            ],
        };
        let rule = config.rule_for("src/lib.rs").unwrap();
        assert_eq!(rule.name, "rust");
        assert_eq!(rule.width, 80);
        assert_eq!(rule.count, DEFAULT_COUNT);
    }

    #[test]
    fn globs_match_nested_and_root_files() {
        let globs = build_globs(&["**/*.rs".to_string()]).unwrap();
        assert!(globs.is_match("src/lib.rs"));
        assert!(globs.is_match("lib.rs"));
        assert!(!globs.is_match("src/lib.ts"));
    }
}
