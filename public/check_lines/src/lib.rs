mod cli;
mod comment;
mod config;
mod directive;
mod doc;
mod report;
mod scan;

#[cfg(feature = "napi")]
pub mod node;

use std::io;
use std::path::PathBuf;

pub use cli::run_cli;
pub use report::{CheckReport, FileReport, Issue, IssueKind};

/// Options for one line check run.
///
/// `root` selects the directory to scan and where `.lines.toml` is resolved.
/// `config` selects an explicit config file; relative paths resolve from `root`.
/// When neither is set, the command searches upward for `.lines.toml`.
#[derive(Clone, Debug, Default)]
pub struct CheckOptions {
    pub root: Option<PathBuf>,
    pub config: Option<PathBuf>,
}

/// Errors raised while loading config, walking files, or reading a source file.
#[derive(Debug, thiserror::Error)]
pub enum CheckError {
    #[error("cannot resolve root {path}: {source}")]
    Root {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("cannot read config {path}: {source}")]
    ConfigRead {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("cannot parse config {path}: {source}")]
    ConfigParse {
        path: PathBuf,
        #[source]
        source: toml::de::Error,
    },
    #[error("invalid glob {pattern}: {source}")]
    Glob {
        pattern: String,
        #[source]
        source: globset::Error,
    },
    #[error("cannot walk {path}: {source}")]
    Walk {
        path: PathBuf,
        #[source]
        source: ignore::Error,
    },
    #[error("cannot read {path}: {source}")]
    Read {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
}

/// Checks every matching source file under the configured root.
///
/// The blocking walk and file scan run inside one `smol::unblock`, so the
/// future can be driven by any async executor while filesystem work stays off
/// the runtime thread. Reports sort by path so output stays stable.
pub async fn check(options: CheckOptions) -> Result<CheckReport, CheckError> {
    let root = config::resolve_root(options.root.as_deref())?;
    let config = config::Config::load(&root, options.config.as_deref())?;
    let scan_root = root.clone();
    let checked = smol::unblock(move || {
        let candidates = scan::collect(&scan_root, &config)?;
        let mut checked = Vec::with_capacity(candidates.len());
        for candidate in candidates {
            checked.push(scan::check(candidate)?);
        }
        checked.sort_by(|left, right| left.path.cmp(&right.path));
        Ok(checked)
    })
    .await?;
    Ok(CheckReport { root, checked })
}
