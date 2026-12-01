# Bootstrap

A project reuses the guide system by adding the package and keeping its own
workspace rules in the root files.
The package writes shared guides into `.contrib/builtin`.
Everything else under `.contrib` stays local to the workspace and is committed.
The split lets the shared set change without overwriting local customizations.

## Install

1. Add `contrib-guides` to the project dev dependencies.
2. Add `"prepare": "contrib-guides"` to the root package scripts.
3. Add `.contrib/builtin/` to the project `.gitignore`.
4. Run `pnpm install` to generate the shared guides.
5. Commit the bootstrap files and any workspace guides under `.contrib`.

## Updating

Bump the `contrib-guides` version and run `pnpm install` again.
The prepare script rewrites `.contrib/builtin` and leaves workspace files alone.
An upgrade also retires unchanged copies from the old flat layout,
while an edited copy stays in place for review.
A project that tracks the package source instead runs its own refresh command
before reading generated guides.
Read the shared `invariants.md` before reading any other generated guide.

## Agent File

The agent file loads the shared invariants first and the router second.
It also carries workspace rules and commands that do not belong in the package.
Update the paths when the output directory is not `.contrib/builtin`.

```md
# Agent Guide

This workspace uses a two-layer guide system.
Shared guides are generated into `.contrib/builtin` and are ignored by git.
Workspace rules and commands live in this file and in `.contrib`.

Read `.contrib/builtin/invariants.md` first; those rules override every guide.
Then read `.contrib/index.md` and classify the request before acting.
Read the matching scenario guide before the first state-changing command;
a merge, squash, or commit reads its guide first and never runs a bare git command.
Finish every file-changing task by writing `.commit`; never commit yourself.
If `.contrib/builtin` is missing, run `pnpm install`.
```

## Contributing File

The human file points at the workspace router and the structure guide.

```md
# Contributing

Run `pnpm install` first; it writes the shared guides to `.contrib/builtin`.
Read `.contrib/index.md` for workspace routing.
Workspace structure and naming live in `.contrib/workspace.md`.
```
