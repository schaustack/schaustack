use std::ffi::OsString;
use std::path::PathBuf;

use clap::Parser;
use terminal_decorate::Decorate;

use crate::{SOURCE_ROOT, WriteOptions, write_embedded};

/// Runs the command line entry point and returns a process exit code.
///
/// The Rust binary and the Node command both delegate here, so the flag and
/// error reporting stay defined once.
pub fn run_cli(args: impl IntoIterator<Item = OsString>) -> u8 {
    let args = std::iter::once(OsString::from("contrib-guides")).chain(args);
    let args = match Args::try_parse_from(args) {
        Ok(args) => args,
        Err(error) => {
            let _ = error.print();
            return error.exit_code() as u8;
        }
    };
    match write_embedded(&args.options()) {
        Ok(written) => {
            for guide in &written {
                println!("{} {}", "write".green(), guide.name);
            }
            println!(
                "{}",
                format!("wrote {} guides", written.len()).bold().green()
            );
            0
        }
        Err(error) => {
            eprintln!("{}", format!("error: {error}").red().bold());
            1
        }
    }
}

#[derive(Debug, Parser)]
#[command(
    name = "contrib-guides",
    about = "Write a shared guide system into a workspace.",
    version
)]
struct Args {
    /// Directory that receives the guide files.
    #[arg(
        short,
        long,
        value_name = "DIRECTORY",
        default_value = ".contrib/builtin"
    )]
    outdir: PathBuf,
}

impl Args {
    fn options(self) -> WriteOptions {
        WriteOptions {
            out_dir: self.outdir,
            root: None,
            source_root: Some(PathBuf::from(SOURCE_ROOT)),
        }
    }
}
