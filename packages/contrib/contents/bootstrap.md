# Bootstrap

A project reuses the guide system by keeping two thin files at its root.
The guides themselves live in the generated `.contrib` directory,
which `pnpm install` creates from the `@schaustack/contrib` package.
Keeping the root files minimal lets the shared set change without edits.

## Install

1. Add `@schaustack/contrib` to the project dev dependencies.
2. Add `"prepare": "contrib"` to the root package scripts.
3. Run `pnpm install` to generate `.contrib`.

## Agent File

The agent bootstrap loads the invariants first and the routing table second.
Update both paths when the output directory is not `.contrib`.

```md
# Agent Guide

This file is the bootstrap for the shared guide system.
Read `.contrib/invariants.md` first; those rules override every guide.
Then read `.contrib/index.md` and load only the guide for the current task.
If `.contrib` is missing, run `pnpm install` before continuing.
```

## Contributing File

The human bootstrap points at the contribution workflow and the routing table.

```md
# Contributing

Install dependencies first; `pnpm install` writes the shared guides to `.contrib`.
Read `.contrib/contributing.md` for the workflow.
Use `.contrib/index.md` to find the guide for the current task.
```
