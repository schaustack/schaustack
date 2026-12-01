# Verify

Read this before reporting a task complete.
Verification is evidence, not a feeling;
run the check that proves the change works, or state clearly why it cannot run.
Unsupported confidence damages trust more than a known gap.

## Verification Commands

1. Read the root `README` and package manifests for test, lint,
   and typecheck scripts.
2. Run the narrowest relevant check first, then broader checks.
3. Never invent a command; ask when the correct command is unknown.
4. Re-run a failed check after fixing it, and quote the final output.

## Review Gate

Run the workspace review gate before preparing a commit.
The gate usually chains review, test, and build, so warnings and a failed
workspace build both fail the command.
No git hook enforces the gate, so the rule lives here and applies to every contributor.
Use the workspace guide for the exact command and its parts.

## Diff Review

1. Inspect `git diff` and `git status` for stray edits and generated files.
2. Confirm the diff matches the request and nothing unrelated slipped in.
3. Remove scratch files and revert experimental edits.
4. Check that links and paths in new documentation resolve.

## Completion Report

1. Name each command run and its result.
2. State skipped checks and the reason.
3. Distinguish verified behavior from assumption.
4. Keep the report short; evidence matters more than narration.

Do not claim success from intent alone.
A change that was never run is unverified, and saying so is better than implying otherwise.
Report what was checked, what was skipped, and what remains uncertain,
so the user can judge the real risk.
