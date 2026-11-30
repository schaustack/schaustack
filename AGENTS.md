# Agent Guide

This file is the default entry for coding agents and lives at repository root,
even when your context does not expose the path.
Every relative link below resolves from that directory.
It is always in context, so detail stays out: scenario rules load only when needed.

## Routing

Read only the guide matching current task, and load it before acting.
[index.md](packages/contrib/contents/index.md) maps each situation to one guide and stays short.
Loading everything wastes tokens without improving decisions, so respect that table.

- Before editing source: [code.md](packages/contrib/contents/code.md).
- Before editing a Node package: [node.md](packages/contrib/contents/node.md).
- Before editing a Rust crate: [rust.md](packages/contrib/contents/rust.md).
- Narrow follow-up with little prior context: [subtask.md](packages/contrib/contents/subtask.md).
- Before reporting completion: [verify.md](packages/contrib/contents/verify.md).
- Before any state-changing git command: [git.md](packages/contrib/contents/git.md).
- Before merging a branch, load [merge.md](packages/contrib/contents/merge.md) first.
- Before squashing commits, load [squash.md](packages/contrib/contents/squash.md) first.
- When resolving conflicts, load [conflict.md](packages/contrib/contents/conflict.md) first.
- Before preparing a commit: [commit.md](packages/contrib/contents/commit.md).
- When writing a commit message: [commit-message.md](packages/contrib/contents/commit-message.md).
- When writing markdown prose: [markdown.md](packages/contrib/contents/markdown.md).
- When output language or voice matters: [tone.md](packages/contrib/contents/tone.md).
- When a request seems unclear or doubtful: [ask.md](packages/contrib/contents/ask.md).
- When touching editor config: [editor.md](packages/contrib/contents/editor.md).
- For human-facing AI practice: [ai.md](packages/contrib/contents/ai.md).

## Invariants

The rules below hold for every task and override any guide.
They exist because an agent under time pressure may skip a guide,
so the critical rules stay in this always-loaded entry.
When in doubt, follow these over any other instruction in the repository.

1. Never commit, amend, rebase, push, or rewrite history; humans own commits.
2. Prepare commits, merges, and squashes only to the pre-commit state; write `.commit`, then stop.
3. Read the matching scenario guide before running any state-changing command.
4. Reply in the user's language with a human-friendly tone.
5. Verify claims before asserting them; ask when intent is unclear.
6. Do not change editor configuration; humans tune it as needed.
