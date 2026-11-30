use std::ffi::OsString;
use std::path::PathBuf;

use clap::Parser;
use terminal_decorate::Decorate;

use crate::{CheckOptions, check, report};

/// Runs the command line entry point and returns a process exit code.
///
/// The Rust binary and the Node command both delegate here, so the flags and
/// error reporting stay defined once. The async check runs on smol.
pub fn run_cli(args: impl IntoIterator<Item = OsString>) -> u8 {
    let args = std::iter::once(OsString::from("check-lines")).chain(args);
    let args = match Args::try_parse_from(args) {
        Ok(args) => args,
        Err(error) => {
            let _ = error.print();
            return error.exit_code() as u8;
        }
    };
    match smol::block_on(check(args.options())) {
        Ok(result) => {
            report::print(&result);
            if result.is_success() { 0 } else { 1 }
        }
        Err(error) => {
            eprintln!("{}", format!("error: {error}").red().bold());
            1
        }
    }
}

#[derive(Debug, Parser)]
#[command(
    name = "check-lines",
    about = "Check line, title, and list widths, list counts, and file lines from .lines.toml.",
    version
)]
struct Args {
    /// Directory to scan. Defaults to the nearest ancestor with .lines.toml.
    #[arg(long, value_name = "PATH")]
    root: Option<PathBuf>,

    /// Config file to read. Relative paths resolve from the scan root.
    #[arg(long, value_name = "PATH")]
    config: Option<PathBuf>,
}

impl Args {
    fn options(self) -> CheckOptions {
        CheckOptions {
            root: self.root,
            config: self.config,
        }
    }
}
