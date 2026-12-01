# @schaustack/contrib

Contributor guides for SchauStack and the command that installs them.
The package holds the shared guide system, and a CLI that writes it into `.contrib`.
Root `AGENTS.md` and `CONTRIBUTING.md` are thin bootstraps that point at the guides.
Process documentation lives in the guide system rather than the root files.

## Guide Set

[contents/index.md](contents/index.md) maps each situation to one guide.
Read only the entry for the current task.
The list below groups the guides by the part of the workflow they cover.

1. `invariants.md`, `index.md`, and `contributing.md` cover the always-loaded
   rules, routing, and contribution workflow.
2. `bootstrap.md` covers the root files for a new project.
3. `code.md`, `cargo.md`, and `node.md` cover source, Cargo manifests,
   and pnpm conventions.
4. `verify.md`, `git.md`, `commit.md`, and `commit-message.md` cover checks
   and commits.
5. `merge.md`, `squash.md`, and `conflict.md` cover branch integration.
6. `markdown.md`, `tone.md`, and `ask.md` cover prose and unclear requests.
7. `subtask.md`, `editor.md`, and `ai.md` cover follow-ups, editor config,
   and AI practice.

## Command

The `contrib` command writes every guide into `.contrib` at the current
working directory. The location resolves from the caller, so a prepare script
at a workspace root can install the set without passing a path.

```sh
contrib
contrib --outdir .contrib
```

`--outdir` selects another directory.
Each run creates the directory, writes the guides, and prints one line per file.
A hidden `.contrib.json` manifest records the set, so a later run removes guides
that the package no longer contains while leaving unrelated files alone.
Links to files outside the guide set are rewritten to resolve from the new location.

## Prepare Script

Add `@schaustack/contrib` to the workspace dev dependencies and call the
command from the root prepare script. `pnpm install` then creates the guide
files even when the source package is not present.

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

A project keeps `AGENTS.md` and `CONTRIBUTING.md` at its root as thin bootstraps.
`AGENTS.md` loads `.contrib/invariants.md` and then `.contrib/index.md`.
`CONTRIBUTING.md` points at `.contrib/contributing.md` and `.contrib/index.md`.
[contents/bootstrap.md](contents/bootstrap.md) holds the full templates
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
