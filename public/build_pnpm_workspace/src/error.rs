use std::io;
use std::path::PathBuf;
use std::process::ExitStatus;
use std::string::FromUtf8Error;

/// Errors raised while discovering, selecting, planning, or running builds.
///
/// Discovery and planning errors stop the command because no reliable build
/// order exists. Package build failures stay in the summary instead, so a
/// caller can inspect partial results without losing the error context here.
#[derive(Debug, thiserror::Error)]
pub enum BuildError {
    #[error("cannot resolve current directory: {source}")]
    CurrentDir {
        #[source]
        source: io::Error,
    },
    #[error("cannot read {path}: {source}")]
    Read {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("cannot parse {path}: {source}")]
    Parse {
        path: PathBuf,
        #[source]
        source: serde_json::Error,
    },
    #[error("package manifest has no name: {path}")]
    MissingName { path: PathBuf },
    #[error("duplicate package name: {name}")]
    DuplicateName { name: String },
    #[error("cannot resolve {path}: {source}")]
    Resolve {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("no pnpm-workspace.yaml found above {path}")]
    NoWorkspace { path: PathBuf },
    #[error("{path} is not a child package in {root}")]
    NotPackage { path: PathBuf, root: PathBuf },
    #[error("run inside a child package, or pass --workspace or --package <PATH>")]
    NoTarget,
    #[error("{path} is not a workspace package; pass --workspace or --package <PATH>")]
    NotWorkspacePackage { path: PathBuf },
    #[error("cannot run pnpm: {source}")]
    Pnpm {
        #[source]
        source: io::Error,
    },
    #[error("pnpm failed with {status}: {message}")]
    PnpmStatus { status: ExitStatus, message: String },
    #[error("cannot decode pnpm output: {source}")]
    PnpmOutput {
        #[source]
        source: FromUtf8Error,
    },
    #[error("dependency cycle among: {packages}")]
    Cycle { packages: String },
    #[error("scheduler channel failed: {message}")]
    Channel { message: String },
}
