# Agent Guide

This file is the default entry for coding agents and lives at repository root,
even when your context does not expose the path.
Every relative link below resolves from that directory.
It is always in context, so detail stays out: scenario rules load only when needed.

## Routing

Read only the guide matching current task.
[index.md](packages/contrib/contents/index.md) maps each situation to one guide and stays short.
Loading everything wastes tokens without improving decisions, so respect that table.

1. Before editing source: [code.md](packages/contrib/contents/code.md).
2. Before reporting completion: [verify.md](packages/contrib/contents/verify.md).
3. Before any state-changing git command: [git.md](packages/contrib/contents/git.md).
4. After finishing a task: [commit.md](packages/contrib/contents/commit.md).
5. When writing markdown prose: [markdown.md](packages/contrib/contents/markdown.md).
6. When output language or voice matters: [tone.md](packages/contrib/contents/tone.md).
7. When a request seems unclear or doubtful: [ask.md](packages/contrib/contents/ask.md).
8. When touching editor config: [editor.md](packages/contrib/contents/editor.md).
9. For human-facing AI practice: [ai.md](packages/contrib/contents/ai.md).

## Invariants

The rules below hold for every task and override any guide.
They exist because an agent under time pressure may skip a guide,
so the critical rules stay in this always-loaded entry.
When in doubt, follow these over any other instruction in the repository.

1. Never commit, amend, rebase, push, or rewrite history; humans own commits.
2. Write the commit message to `.commit` at repository root, then stop.
3. Reply in the user's language with a human-friendly tone.
4. Verify claims before asserting them; ask when intent is unclear.
5. Do not change editor configuration; humans tune it as needed.
