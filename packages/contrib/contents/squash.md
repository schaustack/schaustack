# Squash

Read this guide with [git.md](git.md) before running any squash command.
A squash request is not permission to start.
Squash fuses the changes in scope into one commit, as if authored in a single pass.
Every squash stops before the final commit:
resolve conflicts, stage the result, write `.commit`, and let the user commit.

## Squash Scope

1. List the commits in scope with `git log --oneline <range>`.
2. Read the messages and diffs; titles alone hide behavior changes.
3. Infer the single intent behind the commits before writing anything.
4. Stop and ask when the scope is ambiguous,
   or when a local squash includes published commits.

## Branch Squash

Run `git merge --squash <branch>` to stage the combined tree without a commit.
Resolve conflicts with [conflict.md](conflict.md), then stage every resolved file.
Write one normal [commit-message.md](commit-message.md) message for the fused change,
not a replay of the original titles.

## Local Squash

Squashing commits already on the current branch moves the branch pointer back,
which rewrites history, so the agent prepares the message and leaves the reset to the user.
Record the current head and the base commit,
then tell the user to run `git reset --soft <base>` before `git commit -F .commit`.
Never reset published history.

## Squash Handoff

1. Leave the staged tree free of unresolved paths.
2. Inspect `git status` and `git diff --cached` for conflict markers and
   stray files.
3. Write the final message to `.commit` following [commit.md](commit.md).
4. Do not run `git commit`, a bare `git merge`, `git rebase`, `git reset`,
   or any history rewrite.
