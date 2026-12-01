# build_pnpm_workspace

Build pnpm workspace packages in dependency order from Rust.
The command reads the workspace package graph and runs each package's self-build script
only after its workspace dependencies finish.
It keeps the package-local build separate from the workspace-aware command,
so both callers share one scheduler.

## Usage

`cargo install build_pnpm_workspace` provides the `build-pnpm-workspace` command
(`build-pnpm-workspace.exe` on Windows).
On Windows, Cargo may warn about a PDB output filename collision because the
hyphenated bin name normalizes to the snake_case lib target name.
The warning only affects debug symbols and does not change the built binary.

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
4. `--force` builds every selected package even when its cached checksum
   still matches.

Without a target, the command inspects the current directory.
A directory inside a child package selects that package and its dependencies.
The workspace root has no single package, so it requires `--workspace` or `--package`.

## Node Binding

The crate also ships a Node package named `build-pnpm-workspace`.
It exposes the build entry point through a napi-rs addon, so a script can start
a build without invoking the Rust command line.
Build the native addon and generated loader once from the package root.

```sh
pnpm build:self
```

The napi-rs CLI writes the loader, declaration file, and native addon into `out`.
The package resolves the loader and declarations through its `exports` field.

```ts
import { build } from "build-pnpm-workspace"

const summary = await build({ workspace: true, force: true })
console.log(summary.built, summary.cached, summary.failed)
```

Build failures are reported in `summary.failed`, while discovery and cycle
errors reject the promise. The package also installs a `build-pnpm-workspace`
command that forwards `--workspace`, `--package`, `--script`, and `--force`
to the same binding.

```sh
node bin/build-pnpm-workspace.js --workspace
```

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

## Caching

Before building, the command feeds every input file path and its last modified time
into a SHA-512 digest, then compares the digest with the checksum stored under the
package `node_modules`.
A package whose checksum still matches is reported as cached and skipped.
Skipping is the default; `--force` bypasses the check and rebuilds every selected package.
When a package actually rebuilds, its dependents also rebuild
even if their own inputs are unchanged,
so a dependency change cannot leave dependents with stale output.

In a git work tree the input set is every tracked file in the package.
Outside git, or when the `git` command is unavailable, the command walks the package
and respects configured ignore files;
without one it ignores `node_modules` and keeps everything else.
Files listed in the package `package.json` `files` field are added to the input set as well,
so generated artifacts that the package publishes also participate in the checksum.
The checksum file lives at `node_modules/.build_pnpm_workspace/checksum`.

## Build Scripts

Each package that needs a build keeps its local command under `build:self`.
Its `build` script invokes this command, which builds the package and its workspace dependencies.
The workspace root runs the same command with `--workspace`,
so a root build and a package build follow the same ordering rules.

## Building and Testing

Run `cargo test -p build_pnpm_workspace` from the workspace root.
Run `cargo clippy -p build_pnpm_workspace --all-targets -- -D warnings` for the lint gate.
The full `pnpm gate` command covers formatting, Clippy, Node tests, and Rust tests.
