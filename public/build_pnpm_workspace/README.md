# build_pnpm_workspace

Build pnpm workspace packages in dependency order from Rust.
The command reads the workspace package graph and runs each package's self-build script
only after its workspace dependencies finish.
It keeps the package-local build separate from the workspace-aware command,
so both callers share one scheduler.

## Usage

Run from a child package to build that package and its workspace dependencies.
The command also works from a nested directory inside the package.

```sh
cargo run -p build_pnpm_workspace --
```

Run from the workspace root to build every child package in the workspace.

```sh
cargo run -p build_pnpm_workspace -- --workspace
```

Build one package by its path from the workspace root.
The path may be relative to the root or absolute.

```sh
cargo run -p build_pnpm_workspace -- --package packages/rolldown
```

The selected script defaults to `build:self`.
Pass `--script <NAME>` when a package uses another self-build script name.

## Options

1. `-w, --workspace` builds all child packages; it conflicts with `--package`.
2. `-p, --package <PATH>` builds one package and its buildable dependencies.
3. `--script <NAME>` selects the per-package script; the default is `build:self`.

Without a target, the command inspects the current directory.
A directory inside a child package selects that package and its dependencies.
The workspace root has no single package, so it requires `--workspace` or `--package`.

## Scheduling

The command lists child packages with `pnpm -r list --depth -1 --parseable`
and reads each `package.json` for its name, scripts, and workspace dependencies.
Dependencies come from regular, dev, optional, and peer dependency fields.
A package without the selected script is treated as already built,
so source-only packages never block their dependents.

Each ready package starts as a smol task, and completed tasks release their dependents.
Independent branches therefore build at the same time,
while a package with unmet dependencies stays queued.
A failed build marks its dependents as skipped,
and a dependency cycle is reported before any build starts.

## Build Scripts

Each package that needs a build keeps its local command under `build:self`.
Its `build` script invokes this command, which builds the package and its workspace dependencies.
The workspace root runs the same command with `--workspace`,
so a root build and a package build follow the same ordering rules.

## Building and Testing

Run `cargo test -p build_pnpm_workspace` from the workspace root.
Run `cargo clippy -p build_pnpm_workspace --all-targets -- -D warnings` for the lint gate.
The full `pnpm gate` command covers formatting, Clippy, Node tests, and Rust tests.
