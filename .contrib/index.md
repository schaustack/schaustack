# Workspace Index

Shared workflow guides live in the generated [builtin index](builtin/index.md).
Read the builtin index for code, git, commit, prose, and verification.
Workspace structure and naming live in [workspace.md](workspace.md).
Agent rules and commands live in [AGENTS.md](../AGENTS.md).
Human contribution flow lives in [CONTRIBUTING.md](../CONTRIBUTING.md).

## State Changes

Read [git.md](builtin/git.md) before any command that changes repository state.
Classify the request first: a merge reads [merge.md](builtin/merge.md) before
the first git command, a squash reads [squash.md](builtin/squash.md),
and a commit reads [commit.md](builtin/commit.md).
A bare `git merge` is never allowed because a fast-forward still commits.
