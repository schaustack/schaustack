# Conflict

Read this when a merge, squash, or cherry-pick reports conflicts.
The goal is a tree that keeps both sides working, not a tree without markers.
Resolve every conflict before staging, and never run the final commit.

## Conflict Resolution

1. Read both sides of each conflict; surrounding code shows what each
   change protects.
2. Keep both behaviors working, and re-read callers before deleting either side.
3. Never delete a marker or a hunk without understanding why it existed.
4. Stage only the files you resolved, then inspect `git diff --cached`.
5. Re-run the review gate in [verify.md](verify.md) and fix failures
   before handoff.

## Lockfile Conflicts

1. Never read or merge lockfile conflict markers;
   `pnpm-lock.yaml` and `Cargo.lock` are generated.
2. Keep the manifest resolution, then take either side or delete the lockfile.
3. Regenerate it with `pnpm install` or `cargo generate-lockfile`.
4. Stage the regenerated lockfile only after the command succeeds.
5. Treat the manifests as the source of truth and the lockfile as derived output.

Lockfiles are derived output, so reading their markers wastes context without changing the result.
The manifest decides the resolution, and the lockfile only records what the resolver produced.
Regenerate the lockfile from the manifest instead of trying to reconcile its markers.

## Conflict Report

1. Name each conflict you resolved and the behavior you preserved.
2. State any conflict you could not resolve instead of guessing.
3. Report skipped checks and their reason.
4. Hand off the staged tree through [commit.md](commit.md) without committing.

Conflicts that force a design change belong in the commit message.
State what conflicted and why the resolution changed behavior.
Name the alternative you rejected when the resolution keeps one side instead of both.
