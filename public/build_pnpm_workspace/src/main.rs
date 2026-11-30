use std::process::ExitCode;

use build_pnpm_workspace::run_cli;

fn main() -> ExitCode {
    ExitCode::from(run_cli(std::env::args_os().skip(1)))
}
