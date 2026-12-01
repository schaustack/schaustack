use std::process::ExitCode;

use contrib_guides::run_cli;

fn main() -> ExitCode {
    ExitCode::from(run_cli(std::env::args_os().skip(1)))
}
