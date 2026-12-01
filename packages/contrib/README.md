# @schaustack/contrib

Contributor guides for SchauStack and the command that installs them.
The package owns the shared guide set and a CLI that writes it into `.contrib/builtin`.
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

The `contrib` command writes the bundled guides into `.contrib/builtin`
at the current working directory.
The location resolves from the caller, so a prepare script at a workspace root
can install the set without passing a path.

```sh
contrib
contrib --outdir .contrib/builtin
```

`--outdir` selects another directory.
Each run creates the directory, writes the guides, and prints one line per file.
A hidden `.contrib.json` manifest records the set, so a later run removes guides
that the package no longer contains while leaving unrelated files alone.
The writer also retires a flat guide set left by a pre-`builtin` layout once.
It removes only files that still match the current shared guide, so an edited
or outdated file stays in place for the workspace owner to review.
Links to files outside the guide set are rewritten to resolve from the new location.

## Layers

Shared guides are generated into `.contrib/builtin` and should be ignored by git.
That directory is the only managed path, so everything else under `.contrib`
is workspace-owned, committed, and safe to edit.
A consuming project can keep the local layer small: a routing index plus a
structure guide is enough when the root agent and contributing files already
carry the workspace rules and commands.
A version bump changes only the generated layer on the next install,
and the workspace layer stays untouched by that update.
A project that owns the package source can add a refresh script;
the SchauStack root uses `pnpm guides` to rebuild the local CLI before reading
the generated set.

## Prepare Script

Add `@schaustack/contrib` to the workspace dev dependencies and call the
command from the root prepare script. `pnpm install` then creates the guide
files even when the package source is not present.

```json
{
  "scripts": {
    "prepare": "contrib"
  },
  "devDependencies": {
    "@schaustack/contrib": "^0.0.0"
  }
}
```

## Bootstrap

A project keeps `AGENTS.md` and `CONTRIBUTING.md` at its root.
They carry the workspace-specific rules, commands, and human workflow that
do not belong in the shared package.
Both point at `.contrib/index.md` for routing and at `.contrib/workspace.md`
when the project keeps a structure guide.
[contents/bootstrap.md](contents/bootstrap.md) holds the templates
and the note for a custom output directory.

## Embedded Content

Rolldown inlines the guide text at build time.
The source uses `import.meta.glob` with eager default imports, and the
`importGlobPlugin` from `rolldown/experimental` resolves those entries.
The build sets `moduleTypes` so `.md` imports resolve as text, so the
command bundle carries the content as string data.
An installed package therefore writes the guides without a source directory,
which is what makes the set reusable across workspaces.
A new guide joins the bundle as soon as it lands in `contents`.

## Building and Testing

Run `pnpm build` and `pnpm test` inside this package.
Builds emit the command to `out/cli.js`, which the manifest `bin` points at.
Tests run against the source, and the CLI test reads `out/cli.js`,
so build first or use the root test command, which builds before Vitest.
The root `pnpm review` type-checks every TypeScript file through Oxlint and tsrs.
