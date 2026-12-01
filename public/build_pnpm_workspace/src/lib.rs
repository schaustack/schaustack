mod cache;
mod cli;
mod error;
mod plan;
mod pnpm;
mod scheduler;
mod workspace;

#[cfg(feature = "napi")]
pub mod node;

use terminal_decorate::Decorate;

pub use cli::run_cli;
pub use error::BuildError;
pub use scheduler::BuildSummary;

#[derive(Clone, Debug)]
pub struct BuildOptions {
    pub workspace: bool,
    pub package: Option<String>,
    pub script: String,
    pub force: bool,
}

impl Default for BuildOptions {
    fn default() -> Self {
        Self {
            workspace: false,
            package: None,
            script: "build:self".to_string(),
            force: false,
        }
    }
}

/// Builds the selected pnpm workspace packages in dependency order.
///
/// The caller supplies the same flags the command line accepts,
/// and receives a summary of what happened to each package.
/// Build failures are recorded in the summary rather than returned as an error,
/// so a script can inspect partial results without unwinding the call.
pub fn build(options: BuildOptions) -> Result<BuildSummary, BuildError> {
    let workspace = workspace::Workspace::discover()?;
    let targets = workspace.select(
        options.workspace,
        options.package.as_deref(),
        &options.script,
    )?;
    let plan = plan::Plan::new(&workspace, &targets, &options.script)?;
    if plan.is_empty() {
        println!("{}", "nothing to build".yellow());
        return Ok(BuildSummary::default());
    }
    scheduler::run(&workspace, plan, &options.script, options.force)
}
