use std::process::Command;

#[cfg(windows)]
pub fn command() -> Command {
    let mut command = Command::new("cmd");
    command.arg("/C").arg("pnpm");
    command
}

#[cfg(not(windows))]
pub fn command() -> Command {
    Command::new("pnpm")
}
