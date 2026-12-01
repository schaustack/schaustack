mod cli;
mod guides;
mod links;
mod write;

#[cfg(feature = "napi")]
pub mod node;

use std::path::PathBuf;

pub use cli::run_cli;
pub use links::{is_relative_target, rewrite_links};
pub use write::{WriteError, write_guides};

/// Path of the embedded guide source relative to the workspace root.
///
/// Outward links in the guide text resolve from this directory. The writer
/// only needs the directory depth, so an installed package rewrites links
/// correctly even though the source directory is absent.
pub const SOURCE_ROOT: &str = "public/contrib_guides/contents";

/// One guide file written by [`write_guides`].
#[derive(Clone, Debug)]
pub struct WrittenGuide {
    pub name: String,
    pub path: PathBuf,
}

/// Inputs for one guide write.
#[derive(Clone, Debug)]
pub struct WriteOptions {
    /// Output directory, resolved from the workspace root.
    pub out_dir: PathBuf,
    /// Workspace root; defaults to the current directory.
    pub root: Option<PathBuf>,
    /// Source directory used to rewrite outward links.
    pub source_root: Option<PathBuf>,
}

impl Default for WriteOptions {
    fn default() -> Self {
        Self {
            out_dir: PathBuf::from(".contrib/builtin"),
            root: None,
            source_root: Some(PathBuf::from(SOURCE_ROOT)),
        }
    }
}

/// Writes the embedded guide set.
pub fn write_embedded(options: &WriteOptions) -> Result<Vec<WrittenGuide>, WriteError> {
    write_guides(embedded_guides(), options)
}

pub(crate) fn embedded_guides() -> &'static [(&'static str, &'static str)] {
    guides::all()
}
