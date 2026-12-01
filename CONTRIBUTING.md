# Contributing

Thanks for contributing to SchauStack.
Workspace rules and commands live in [AGENTS.md](AGENTS.md).
Workspace structure and naming live in [.contrib/workspace.md](.contrib/workspace.md).
Shared guides are generated into `.contrib/builtin` by `pnpm install`.
Run `pnpm guides` to refresh the generated copy from source before reading it.

## Start Here

- Workspace routing: [.contrib/index.md](.contrib/index.md).
- Workspace structure: [.contrib/workspace.md](.contrib/workspace.md).
- Agent rules and commands: [AGENTS.md](AGENTS.md).
- Shared guide source:
  [public/contrib_guides/contents](public/contrib_guides/contents).
- Shared routing: [contents/index.md](public/contrib_guides/contents/index.md).

## AI-Assisted Path

AI agents are good at the mechanical parts:
reading rules, running checks, and drafting commit messages.
The agent loads the guides it needs from [.contrib/index.md](.contrib/index.md),
so your own time goes to review and direction.
That split keeps the process cheap without hiding decisions from you.

1. Open the repository in a tool that loads the root `AGENTS.md`.
2. Give one scoped task per session, with a clear goal and acceptance criteria.
3. Skim [ai.md](.contrib/builtin/ai.md) for practices that get good results.
4. Review `git diff` yourself; do not trust a summary alone.
5. Stage reviewed files with `git add`, or stage everything with `git add -A`.
6. Run `git commit -F .commit` once the staged diff looks right.

## Traditional Path

You can contribute without any AI tool.
Read only what the current task needs instead of everything at once.
[.contrib/index.md](.contrib/index.md) maps each workspace scenario to its guide.
Use [builtin/index.md](.contrib/builtin/index.md) for shared workflow guides.

## Before Commit

Run `pnpm gate` from the repository root before staging a commit.
[AGENTS.md](AGENTS.md) lists the gate parts and focused alternatives.
No git hook enforces the gate, so it is a process requirement rather than an automatic block.

## Guide Changes

Add a shared rule under `public/contrib_guides/contents` and update its `index.md`.
Add workspace-specific guidance here, in [AGENTS.md](AGENTS.md),
or in a focused guide under `.contrib`.
Run `pnpm guides` after a shared change.
Never edit `.contrib/builtin`; the next run replaces it.
