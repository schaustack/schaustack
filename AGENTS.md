# Agent Guide

This workspace uses a two-layer guide system.
Shared guides are generated into `.contrib/builtin` and are ignored by git.
Workspace rules and commands live in this file and in `.contrib`.

## Read Order

Before reading any generated guide, run `pnpm guides` from the repository root.
The command runs the Rust `contrib-guides` CLI and rewrites `.contrib/builtin`,
so the generated set matches `public/contrib_guides/contents`.
Run `pnpm install` first when dependencies or the CLI are missing.
If `pnpm guides` cannot run, read the same files under
`public/contrib_guides/contents`; the source is authoritative.

1. Read `.contrib/builtin/invariants.md` for the shared rules.
2. Read this file for the workspace rules and commands.
3. Read `.contrib/index.md` and load only the guide for the current task
   before any command that changes files or repository state.

## Scenario Guides

Classify the request before acting, then read its guide before the first command.
A request is never permission to run the command.

1. Merge a branch: `.contrib/builtin/merge.md`, then `git.md`.
2. Squash commits: `.contrib/builtin/squash.md`, then `git.md`.
3. Prepare a commit: `.contrib/builtin/commit.md` and `commit-message.md`.
4. Resolve conflicts: `.contrib/builtin/conflict.md`.
5. Verify a change: `.contrib/builtin/verify.md`.

For any other task, read the matching entry in `.contrib/index.md`.
A bare `git merge` is never allowed, because a fast-forward still commits.

## Task Completion

1. Finish every task that changes files by writing `.commit`,
   even when the user did not ask for a commit.
2. Follow `.contrib/builtin/commit-message.md` for the message format
   and `.contrib/builtin/commit.md` for the handoff steps.
3. Never commit, amend, rebase, push, or rewrite history;
   the user reviews `.commit` and commits.

## Workspace Rules

1. Never edit `.contrib/builtin`; edit `public/contrib_guides/contents`.
2. Run `pnpm guides` before reading generated guides, so `builtin` matches source.
3. Keep generic rules in `public/contrib_guides/contents` for sharing.
4. Keep only workspace structure, naming, or command rules in this file.
5. Treat `.vscode` settings as human-owned and never rewrite them.
6. Correct a wrong guide in a small commit instead of working around it.

## Workspace Commands

1. `pnpm guides` runs the Rust guide CLI and refreshes `.contrib/builtin`.
2. `pnpm build:rust` builds every Rust crate so prepare and tools are ready.
3. `pnpm fmt` writes Node and Rust formatting across the workspace.
4. `pnpm review` checks formatting, lint, types, and source line limits.
5. `pnpm test` builds Node packages, then runs Vitest and Cargo tests.
6. `pnpm build` builds every child package in dependency order.
7. `pnpm lines` checks line width and list rules against `.lines.toml`.

`pnpm gate` runs `pnpm review`, `pnpm test`, and `pnpm build` in that order.
Any warning or failed workspace build fails the gate.
The gate is a process requirement because no git hook enforces it.
The root `prepare` runs `pnpm build:rust` first, then writes guides,
then builds the Node packages, so a fresh `pnpm install` needs only Cargo.

1. `pnpm review:node` runs Oxfmt and Oxlint for Node and documentation files.
2. `pnpm review:rust` runs Rustfmt and Clippy with warnings denied.
3. `pnpm test:node` builds packages, then runs Vitest across the workspace.
4. `pnpm test:rust` runs the Cargo workspace tests.
5. `pnpm build:napi` builds packages through the Node napi binding.
6. `pnpm fmt:node` or `pnpm fmt:rust` formats only one language.

## Guide Changes

1. Add a shared rule under `public/contrib_guides/contents`
   and update its `index.md`.
2. Add a workspace rule to this file or a focused guide under `.contrib`.
3. Run `pnpm guides` after a shared change and commit only tracked files.
4. Keep each shared guide atomic and link across files instead of repeating rules.

The generated manifest at `builtin/.contrib.json` lists the current shared set.
The writer removes retired shared guides and preserves workspace files.
An upgrade also retires unchanged copies from the old flat layout,
while an edited copy stays in place for review.
