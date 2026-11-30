# Code

Read this before editing source; the repository is a monorepo for TypeScript and Rust tooling.
Check the target package before assuming conventions.
Existing patterns win over personal preference, so inspect neighboring files first.

## Changes

1. Follow patterns already present in neighboring files.
2. Change only what the task requires; skip drive-by refactors.
3. Keep diffs reviewable; split unrelated work into separate commits.
4. Leave formatting, imports, and naming consistent with the file.
5. Remove debug output, temporary files, and dead code before finishing.
6. Wrap comment lines at sentence or clause boundaries, not to fill a width.

## Dependencies

1. Never assume a library exists; confirm it in the manifest or existing imports.
2. Prefer standard library and installed packages over new dependencies.
3. Add a dependency only when the task clearly needs it, and say why.
4. Keep runtime and dev dependencies correctly classified.

## Safety

1. Never hardcode secrets, tokens, or credentials in code, tests, or fixtures.
2. Validate input at trust boundaries.
3. Prefer explicit errors over silent fallbacks.
4. Avoid comments unless asked; code should explain itself.

When no convention exists for a choice,
pick the simplest idiomatic option for the language and record the choice in the commit message.
Consistency with the surrounding file beats novelty every time,
because readers learn patterns from neighbors first.
