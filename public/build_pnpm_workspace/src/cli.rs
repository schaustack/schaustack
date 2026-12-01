use std::ffi::OsString;

use clap::Parser;
use terminal_decorate::Decorate;

use crate::{BuildOptions, build};

#[derive(Debug, Parser)]
#[command(
    name = "build_pnpm_workspace",
    about = "Build pnpm workspace packages in dependency order.",
    version
)]
struct Args {
    /// Build every child package in the workspace.
    #[arg(short, long, conflicts_with = "package")]
    workspace: bool,

    /// Child package path, resolved from the workspace root.
    #[arg(short = 'p', long, value_name = "PATH")]
    package: Option<String>,

    /// Package script that builds a single package.
    #[arg(long, default_value = "build:self", value_name = "NAME")]
    script: String,

    /// Build every selected package even when its cached checksum matches.
    #[arg(long)]
    force: bool,
}

impl Args {
    fn options(self) -> BuildOptions {
        BuildOptions {
            workspace: self.workspace,
            package: self.package,
            script: self.script,
            force: self.force,
        }
    }
}

/// Runs the command line entry point and returns a process exit code.
///
/// The Rust binary and the Node command both delegate here, so the flags and
/// error reporting stay defined once.
pub fn run_cli(args: impl IntoIterator<Item = OsString>) -> u8 {
    let args = std::iter::once(OsString::from("build-pnpm-workspace")).chain(args);
    let args = match Args::try_parse_from(args) {
        Ok(args) => args,
        Err(error) => {
            let _ = error.print();
            return error.exit_code() as u8;
        }
    };
    match build(args.options()) {
        Ok(summary) if summary.failed.is_empty() => 0,
        Ok(summary) => {
            eprintln!(
                "{}",
                format!(
                    "error: {} package(s) failed: {}",
                    summary.failed.len(),
                    summary.failed.join(", ")
                )
                .red()
                .bold()
            );
            1
        }
        Err(error) => {
            eprintln!("{}", format!("error: {error}").red().bold());
            1
        }
    }
}
