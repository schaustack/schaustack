# Merge

Read this guide with [git.md](git.md) before running any merge command.
A merge request is not permission to start.
Merge the named branch into the current branch, never the reverse.
A bare `git merge` is never allowed: a fast-forward still moves the branch,
so it commits before anyone can review.
Every merge stops before the final commit:
resolve conflicts, stage the result, write `.commit`, and let the user commit.

## Merge Planning

1. Identify the current branch and the branch the user named.
2. Require a clean working tree; ask the user to commit or stash unrelated changes.
3. List the extra commits with `git log --oneline HEAD..<branch>` before touching
   the tree.
4. Read those commits and their diffs; titles alone hide behavior changes.
5. Stop and ask when the branch is unknown, current, already merged,
   or adds no commits.
6. Confirm the review gate in [verify.md](verify.md) can run on the merged tree.

## Rebase Merge

One extra commit keeps history linear, so replay it onto the current branch.
Run `git cherry-pick --no-commit <commit>` to stage the change without a commit.
This produces the tree a rebase merge would produce, without rewriting history.
Resolve conflicts with [conflict.md](conflict.md), then stage every resolved file.
Without conflicts, reuse the original commit message verbatim in `.commit`.
With conflicts that forced extra changes, extend the original message with reasoning:
explain what conflicted, why the resolution changed behavior, and what the user should check.

## Merge Commit

More than one extra commit needs a merge commit that records the branch point.
Run `git merge --no-commit --no-ff <branch>`, then resolve every conflict before staging.
Use [conflict.md](conflict.md) for each conflict.
Write a new message in the [commit-message.md](commit-message.md) shape, with these differences.

1. Keep the title shape and lowercase style, using a normal type such as
   `feat`, `fix`, or `perf`, never `merge`.
2. Replace the ordered aspect list with an unordered list of every extra
   commit title.
3. Above twenty titles, keep the oldest ten, a line with `...`,
   then the newest ten.
4. Keep the motivation paragraph, then explain only the important commits
   under `##`.
5. State how conflicts were resolved when the resolution changed behavior
   or design.

## Merge Handoff

1. Leave the resolved merge staged and the working tree free of unresolved paths.
2. Inspect `git status` and `git diff --cached` for conflict markers and
   stray files.
3. Write the final message to `.commit` following [commit.md](commit.md).
4. Do not run `git commit`, a bare `git merge`, `git rebase`, `git reset`,
   or any history rewrite.
