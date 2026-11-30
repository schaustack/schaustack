mod cache;
mod plan;
mod pnpm;
mod scheduler;
mod workspace;

use std::error::Error;
use std::process::ExitCode;

use clap::Parser;
use terminal_decorate::Decorate;

use crate::plan::Plan;
use crate::workspace::Workspace;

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
    #[arg(short, long, value_name = "PATH")]
    package: Option<String>,

    /// Package script that builds a single package.
    #[arg(long, default_value = "build:self", value_name = "NAME")]
    script: String,

    /// Build every selected package even when its cached checksum matches.
    #[arg(long)]
    force: bool,
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{}", format!("error: {error}").red().bold());
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let args = Args::parse();
    let workspace = Workspace::discover()?;
    let targets = workspace.select(args.workspace, args.package.as_deref(), &args.script)?;
    let plan = Plan::new(&workspace, &targets, &args.script)?;
    if plan.is_empty() {
        println!("{}", "nothing to build".yellow());
        return Ok(());
    }
    scheduler::run(&workspace, plan, &args.script, args.force)
}
