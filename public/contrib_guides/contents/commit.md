# Commit

Read this before preparing any commit, merge commit, or squash commit.
The agent never runs `git commit`;
it writes the final message to `.commit` and stops.
The user reviews the message, stages or confirms the diff,
then runs `git commit -F .commit` themselves.

## Default Handoff

Write `.commit` at the end of every task that changes files,
even when the user did not ask for a commit.
Treat it as the standard handoff rather than an optional extra.
Check the existing file before writing it.
If it came from an earlier session, regenerate it from the current diff.
If this session already wrote it, update it to match the latest changes.
Never leave an old message in place when the pending diff no longer matches it.

## Handoff Steps

1. Confirm the change belongs to the current task and unrelated files
   stay unstaged.
2. Run the workspace review gate described in [verify.md](verify.md),
   or state why it cannot run.
3. Write or update one message from [commit-message.md](commit-message.md)
   in `.commit`.
4. Stop without committing, amending, or rewriting history.
5. Leave the index and working tree in a state the user can inspect and finish.

## Staging Rules

A normal change is staged by the user after review,
so the agent writes `.commit` and leaves staging to them.
A merge or squash stages its own result;
after conflict resolution, stage only the files you resolved.
Never stage unrelated work just to make the tree look complete.

## Branch Operations

Merging and squashing have their own guides:
read [merge.md](merge.md) or [squash.md](squash.md) before running either.
Those guides stage the result and hand the final message back here.
