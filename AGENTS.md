# Agent Guide

This workspace uses a two-layer guide system.
Shared guides are generated into `.contrib/builtin` and are ignored by git.
Workspace rules and commands live in this file and in `.contrib`.

## Read Order

Before reading any generated guide, run `pnpm guides` from the repository root.
The command rebuilds the local `@schaustack/contrib` CLI and rewrites
`.contrib/builtin`, so the generated set matches `packages/contrib/contents`.
Run `pnpm install` first when dependencies or the CLI are missing.

1. Read `.contrib/builtin/invariants.md` for the shared rules.
2. Read this file for the workspace rules and commands.
3. Read `.contrib/index.md` and load only the guide for the current task.

## Workspace Rules

1. Never edit `.contrib/builtin`; edit `packages/contrib/contents`.
2. Run `pnpm guides` before reading generated guides, so `builtin` matches source.
3. Keep generic rules in `packages/contrib/contents` for sharing.
4. Keep only workspace structure, naming, or command rules in this file.
5. Treat `.vscode` settings as human-owned and never rewrite them.
6. Correct a wrong guide in a small commit instead of working around it.

## Workspace Commands

1. `pnpm guides` rebuilds the guide CLI and refreshes `.contrib/builtin`.
2. `pnpm fmt` writes Node and Rust formatting across the workspace.
3. `pnpm review` checks formatting, lint, types, and source line limits.
4. `pnpm test` builds Node packages, then runs Vitest and Cargo tests.
5. `pnpm build` builds every child package in dependency order.
6. `pnpm lines` checks line width and list rules against `.lines.toml`.

`pnpm gate` runs `pnpm review`, `pnpm test`, and `pnpm build` in that order.
Any warning or failed workspace build fails the gate.
The gate is a process requirement because no git hook enforces it.

1. `pnpm review:node` runs Oxfmt and Oxlint for Node and documentation files.
2. `pnpm review:rust` runs Rustfmt and Clippy with warnings denied.
3. `pnpm test:node` builds packages, then runs Vitest across the workspace.
4. `pnpm test:rust` runs the Cargo workspace tests.
5. `pnpm build:napi` builds packages through the Node napi binding.
6. `pnpm fmt:node` or `pnpm fmt:rust` formats only one language.

## Guide Changes

1. Add a shared rule under `packages/contrib/contents` and update its `index.md`.
2. Add a workspace rule to this file or a focused guide under `.contrib`.
3. Run `pnpm guides` after a shared change and commit only tracked files.
4. Keep each shared guide atomic and link across files instead of repeating rules.

The generated manifest at `builtin/.contrib.json` lists the current shared set.
The writer removes retired shared guides and preserves workspace files.
An upgrade also retires unchanged copies from the old flat layout,
while an edited copy stays in place for review.
