use std::collections::VecDeque;
use std::error::Error;
use std::io;
use std::process::Output;

use terminal_decorate::Decorate;

use crate::cache;
use crate::plan::Plan;
use crate::pnpm;
use crate::workspace::{Package, Workspace};

enum Completion {
    Built(usize),
    Cached(usize),
    Failure(usize, Output),
    SpawnFailure(usize, io::Error),
}

#[derive(Clone, Debug, Default)]
pub struct BuildSummary {
    pub built: Vec<String>,
    pub cached: Vec<String>,
    pub skipped: Vec<String>,
    pub failed: Vec<String>,
}

pub fn run(
    workspace: &Workspace,
    plan: Plan,
    script: &str,
    force: bool,
) -> Result<BuildSummary, Box<dyn Error>> {
    smol::block_on(run_async(workspace, plan, script, force))
}

async fn run_async(
    workspace: &Workspace,
    plan: Plan,
    script: &str,
    force: bool,
) -> Result<BuildSummary, Box<dyn Error>> {
    let total = plan.buildable.len();
    let (sender, receiver) = async_channel::unbounded();
    let mut indegree = plan.deps.iter().map(Vec::len).collect::<Vec<_>>();
    let mut blocked = vec![false; workspace.packages.len()];
    let mut dirty = vec![false; workspace.packages.len()];
    let mut ready = plan
        .buildable
        .iter()
        .copied()
        .filter(|&index| indegree[index] == 0)
        .collect::<VecDeque<_>>();
    let mut finished = 0usize;
    let mut skipped = 0usize;
    let mut summary = BuildSummary::default();

    for index in ready.drain(..) {
        spawn(workspace, index, script, force, sender.clone());
    }

    while finished + skipped < total {
        let completion = receiver
            .recv()
            .await
            .map_err(|error| io::Error::other(error.to_string()))?;
        match completion {
            Completion::Built(index) => {
                finished += 1;
                summary.built.push(workspace.packages[index].name.clone());
                println!(
                    "{} {}",
                    "built".green().bold(),
                    (&workspace.packages[index].name).green()
                );
                for &dependent in &plan.dependents[index] {
                    if blocked[dependent] {
                        continue;
                    }
                    dirty[dependent] = true;
                    indegree[dependent] -= 1;
                    if indegree[dependent] == 0 {
                        spawn(
                            workspace,
                            dependent,
                            script,
                            force || dirty[dependent],
                            sender.clone(),
                        );
                    }
                }
            }
            Completion::Cached(index) => {
                finished += 1;
                summary.cached.push(workspace.packages[index].name.clone());
                for &dependent in &plan.dependents[index] {
                    if blocked[dependent] {
                        continue;
                    }
                    indegree[dependent] -= 1;
                    if indegree[dependent] == 0 {
                        spawn(
                            workspace,
                            dependent,
                            script,
                            force || dirty[dependent],
                            sender.clone(),
                        );
                    }
                }
            }
            Completion::Failure(index, output) => {
                finished += 1;
                summary.failed.push(workspace.packages[index].name.clone());
                println!(
                    "{} {}",
                    "failed".red().bold(),
                    (&workspace.packages[index].name).red()
                );
                print_output(&output);
                skip_dependents(
                    &plan,
                    &mut blocked,
                    &mut skipped,
                    &mut summary,
                    index,
                    workspace,
                );
            }
            Completion::SpawnFailure(index, error) => {
                finished += 1;
                summary.failed.push(workspace.packages[index].name.clone());
                println!(
                    "{} {}: {}",
                    "failed".red().bold(),
                    (&workspace.packages[index].name).red(),
                    error
                );
                skip_dependents(
                    &plan,
                    &mut blocked,
                    &mut skipped,
                    &mut summary,
                    index,
                    workspace,
                );
            }
        }
    }

    let counts = format!(
        "{} built, {} cached, {} skipped, {} failed",
        summary.built.len(),
        summary.cached.len(),
        summary.skipped.len(),
        summary.failed.len()
    );
    if summary.failed.is_empty() {
        println!("{} {}", "finished".green().bold(), counts.green());
    } else {
        println!("{} {}", "finished".green().bold(), counts.red());
    }
    Ok(summary)
}

fn skip_dependents(
    plan: &Plan,
    blocked: &mut [bool],
    skipped: &mut usize,
    summary: &mut BuildSummary,
    index: usize,
    workspace: &Workspace,
) {
    let mut stack = plan.dependents[index].clone();
    while let Some(dependent) = stack.pop() {
        if blocked[dependent] {
            continue;
        }
        blocked[dependent] = true;
        *skipped += 1;
        summary
            .skipped
            .push(workspace.packages[dependent].name.clone());
        println!(
            "{} {}",
            "skipped".yellow().bold(),
            (&workspace.packages[dependent].name).yellow()
        );
        stack.extend(plan.dependents[dependent].iter().copied());
    }
}

fn spawn(
    workspace: &Workspace,
    index: usize,
    script: &str,
    force: bool,
    sender: async_channel::Sender<Completion>,
) {
    let package = workspace.packages[index].clone();
    let location = package
        .dir
        .strip_prefix(&workspace.root)
        .unwrap_or(&package.dir)
        .display()
        .to_string();
    let script = script.to_string();
    smol::spawn(async move {
        let completion = run_package(index, package, script, force, location).await;
        let _ = sender.send(completion).await;
    })
    .detach();
}

async fn run_package(
    index: usize,
    package: Package,
    script: String,
    force: bool,
    location: String,
) -> Completion {
    if !force {
        let fresh = {
            let package = package.clone();
            let script = script.clone();
            smol::unblock(move || cache::is_fresh(&package, &script)).await
        };
        match fresh {
            Ok(true) => {
                println!(
                    "{} {} {}",
                    "cached".dim().bold(),
                    (&package.name).dim(),
                    format!("({location})").dim()
                );
                return Completion::Cached(index);
            }
            Ok(false) => {}
            Err(error) => eprintln!(
                "{} {}: {}",
                "cache check failed".yellow().bold(),
                (&package.name).yellow(),
                error
            ),
        }
    }
    println!(
        "{} {} {}",
        "building".cyan().bold(),
        (&package.name).cyan(),
        format!("({location})").dim()
    );
    let dir = package.dir.clone();
    let build_script = script.clone();
    let output = smol::unblock(move || {
        pnpm::command()
            .arg("run")
            .arg(&build_script)
            .current_dir(&dir)
            .output()
    })
    .await;
    match output {
        Ok(output) if output.status.success() => {
            let updated = {
                let package = package.clone();
                let script = script.clone();
                smol::unblock(move || cache::update(&package, &script)).await
            };
            if let Err(error) = updated {
                eprintln!(
                    "{} {}: {}",
                    "cache write failed".yellow().bold(),
                    (&package.name).yellow(),
                    error
                );
            }
            Completion::Built(index)
        }
        Ok(output) => Completion::Failure(index, output),
        Err(error) => Completion::SpawnFailure(index, error),
    }
}

fn print_output(output: &Output) {
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    if !stdout.trim().is_empty() {
        println!("{}", stdout.trim_end().dim());
    }
    if !stderr.trim().is_empty() {
        eprintln!("{}", stderr.trim_end().dim());
    }
}
