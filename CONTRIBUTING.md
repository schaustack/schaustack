# Contributing

Thanks for contributing to SchauStack.
This file is the entry point for human contributors; coding agents get [AGENTS.md](AGENTS.md).
The project supports AI-assisted development and treats it as the common path,
but nothing here requires an AI tool.
Human-only development is fully supported, and the guides work either way.

## AI-Assisted Path

AI agents are good at the mechanical parts:
reading rules, running checks, and drafting commit messages.
The agent loads the guides it needs from [index.md](packages/contrib/contents/index.md),
so your own time goes to review and direction.
That split keeps the process cheap without hiding decisions from you.

1. Open the repository in a tool that loads [AGENTS.md](AGENTS.md) from
   repository root.
2. Give one scoped task per session, with a clear goal and acceptance criteria.
3. Skim [ai.md](packages/contrib/contents/ai.md) for practices that get
   good results.
4. Review `git diff` yourself; do not trust a summary alone.
5. Stage reviewed files with `git add`, or stage everything with `git add -A`.
6. Run `git commit -F .commit` once the staged diff looks right.

## Traditional Path

You can contribute without any AI tool.
The rules are detailed, so read only what the current task needs instead of everything at once.
[index.md](packages/contrib/contents/index.md) maps each scenario to the guide that covers it.

## Before Commit

Run `pnpm gate` from the repository root before staging a commit.
It covers format, review, and test for node and rust, and warnings fail.
No git hook enforces this, so the gate is a process requirement rather than an automatic block.

## Guide Set

Each guide covers one scenario, so you never need to hold the whole process in your head.
If a rule is missing or wrong,
fix it in a small commit instead of working around it locally.
The guides only work when everyone follows the same set,
and treating them as shared infrastructure keeps contributions predictable.
