# Git

Read this before any command that changes repository state.
Inspection is always safe; mutation needs a reason and a known way back.
When the two conflict, prefer the read-only command and ask the user before changing anything.

## Hard Limits

History belongs to humans.
These limits protect work the user may not have committed yet,
and they hold even when a task seems to require a commit.
Violating them can destroy unrecoverable state that no later command can rebuild.

1. Never commit, amend, rebase, push, tag, or rewrite history;
   never run a bare merge.
2. Never change git config, hooks, remotes, or branch protection.
3. Never discard user work, including staged and unstaged changes.
4. Never create branches or worktrees unless the user asks.

## Safe Commands

1. Inspect with `git status`, `git diff`, `git diff --staged`, and `git log`.
2. Stage with `git add` to test a hunch, then restore the previous index state.
3. Restore only changes you introduced, using `git restore` on specific paths.
4. Never restore editor configuration; a change under `.vscode` belongs to
   the user.
5. Explain any state change and its reversal before running it.
6. Leave the repository in the state the user expects, including untracked files.

Staging is a scratch pad, not a commitment.
When unsure, inspect first and ask instead of resetting anything.
Any index change must be reversible by the user in one command,
so keep staging narrow and explain it before running it.

## Merge and Squash

A user-requested merge follows [merge.md](merge.md);
a squash follows [squash.md](squash.md).
Both stop before the commit, and the allowed forms are
`git merge --no-commit`, `git merge --squash`, and `git cherry-pick --no-commit`.
Read [conflict.md](conflict.md) when conflicts appear.
They still change the working tree and index, so require a clean tree and a known way back.
The agent never runs a bare `git merge`, `git rebase`, or `git reset`.

## Git Handoff

Write the commit message to `.commit` and stop.
Never run the commit yourself, even when the user seems to approve;
they stage reviewed files and run `git commit -F .commit` after review.
Approval to draft is not approval to commit, and no phrasing from the user changes that split.
