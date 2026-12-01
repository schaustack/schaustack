# contrib-guides

Reusable contributor guides and the command that installs them.
The crate owns the shared guide set and a CLI that writes it into `.contrib/builtin`.
Workspace-specific rules live in the consuming project's root files and `.contrib`.
Root `AGENTS.md` and `CONTRIBUTING.md` are entry points, not just bootstraps.

## Guide Set

[contents/index.md](contents/index.md) maps each shared situation to one guide.
Read only the entry for the current task.
The shared set covers layout, tests, source, git, commit, merge, prose, and AI practice.
Repository names, commands, and configuration stay in the consuming project.

1. `invariants.md` and `index.md` cover always-loaded rules and shared routing.
2. `bootstrap.md` covers installing the system in a new project.
3. `node.md` and `cargo.md` cover package and crate conventions.
4. `node-test.md` and `cargo-test.md` cover test placement and setup.
5. `code.md`, `verify.md`, and `git.md` cover source, checks, and state changes.
6. `commit.md` and `commit-message.md` cover commit prep and wording.
7. `merge.md`, `squash.md`, and `conflict.md` cover branch integration.
8. `markdown.md`, `tone.md`, `ask.md`, and `subtask.md` cover prose and requests.
9. `ai.md` and `editor.md` cover AI practice and editor ownership.

## Command

`cargo install contrib_guides` provides the `contrib-guides` command
(`contrib-guides.exe` on Windows).
On Windows, Cargo may warn about a PDB output filename collision because the
hyphenated bin name normalizes to the snake_case lib target name.
The warning only affects debug symbols and does not change the built binary.

The `contrib-guides` command writes the bundled guides into `.contrib/builtin`
at the current working directory.
The location resolves from the caller, so a prepare script at a workspace root
can install the set without passing a path.

```sh
contrib-guides
contrib-guides --outdir .contrib/builtin
```

`--outdir` selects another directory.
Each run creates the directory, writes the guides, and prints one line per file.
A hidden `.contrib.json` manifest records the set, so a later run removes guides
that the crate no longer contains while leaving unrelated files alone.
The writer also retires a flat guide set left by a pre-`builtin` layout once.
It removes only files that still match the current shared guide, so an edited
or outdated file stays in place for the workspace owner to review.
Links to files outside the guide set are rewritten to resolve from the new location.

The crate also ships a Node package named `contrib-guides` through a napi-rs addon.
Its `bin` entry forwards to the same command, so an installed dependency can run
`contrib-guides` from a prepare script without a Rust toolchain.
Build the native addon and generated loader once from the package root.

```sh
pnpm build:self
```

```ts
import { writeGuides } from "contrib-guides"

const written = await writeGuides({ outDir: ".contrib/builtin" })
console.log(written.length)
```

## Layers

Shared guides are generated into `.contrib/builtin` and should be ignored by git.
That directory is the only managed path, so everything else under `.contrib`
is workspace-owned, committed, and safe to edit.
A consuming project can keep the local layer small: a routing index plus a
structure guide is enough when the root agent and contributing files already
carry the workspace rules and commands.
A version bump changes only the generated layer on the next install,
and the workspace layer stays untouched by that update.
A project that owns the crate source can add a refresh script;
a source-owning workspace uses `pnpm guides` to run the local CLI before
reading the generated set.

## Prepare Script

Add `contrib-guides` to the workspace dev dependencies and call the command
from the root prepare script. `pnpm install` then creates the guide files
even when the crate source is not present.

```json
{
  "scripts": {
    "prepare": "contrib-guides"
  },
  "devDependencies": {
    "contrib-guides": "^0.0.0"
  }
}
```

A source-owning workspace can run the Rust binary before the Node package
exists. It builds every crate with `cargo build`, then runs
`cargo run -p contrib_guides`, so a fresh install needs only Cargo.

## Bootstrap

A project keeps `AGENTS.md` and `CONTRIBUTING.md` at its root.
They carry the workspace-specific rules, commands, and human workflow that
do not belong in the shared package.
Both point at `.contrib/index.md` for routing and at `.contrib/workspace.md`
when the project keeps a structure guide.
[contents/bootstrap.md](contents/bootstrap.md) holds the templates
and the note for a custom output directory.

## Embedded Content

`build.rs` lists every `contents/*.md` file and generates a table of
`include_str!` entries, so the compiler embeds each guide as string data.
A new guide joins the bundle as soon as it lands in `contents`.
An installed package therefore writes the guides without a source directory,
which is what makes the set reusable across workspaces.

## Building and Testing

Run `cargo test -p contrib_guides` from the workspace root.
Run `cargo clippy -p contrib_guides --all-targets -- -D warnings` for the lint gate.
The full `pnpm gate` command covers formatting, Clippy, Node tests, and Rust tests.
