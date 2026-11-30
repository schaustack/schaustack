# Conflict

Read this when a merge, squash, or cherry-pick reports conflicts.
The goal is a tree that keeps both sides working, not a tree without markers.
Resolve every conflict before staging, and never run the final commit.

## Resolution

1. Read both sides of each conflict; surrounding code shows what each change protects.
2. Keep both behaviors working, and re-read callers before deleting either side.
3. Never delete a marker or a hunk without understanding why it existed.
4. Stage only the files you resolved, then inspect `git diff --cached`.
5. Re-run the review gate in [verify.md](verify.md) and fix failures before handoff.

## Report

1. Name each conflict you resolved and the behavior you preserved.
2. State any conflict you could not resolve instead of guessing.
3. Report skipped checks and their reason.
4. Hand off the staged tree through [commit.md](commit.md) without committing.

Conflicts that force a design change belong in the commit message;
state what conflicted and why the resolution changed behavior.
