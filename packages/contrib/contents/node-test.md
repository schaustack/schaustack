# Node Test

Read this before adding or moving a TypeScript test.
Tests are evidence for behavior that code review cannot establish cheaply.
They are not a quota, so a package without a worthwhile test carries no test file or config.

## When to Test

1. Add a test only when the logic is complex or hard to follow in review.
2. Target error-prone branches, such as parsing, fallback, and boundary handling.
3. Validate higher-level behavior that several modules must agree on.
4. Skip a test when a short proof from the code settles the question.
5. Keep the suite small enough that every test earns its maintenance cost.

## File Layout

1. For one source file, place `xxx.test.ts` beside `xxx.ts`.
2. For behavior spanning several source files, place `tests/xxx.test.ts`.
3. Name the test after the behavior, not the internal helper it happens to call.
4. Keep the name a short, concrete phrase; it should still say what changes.
5. Add a doc comment when setup or assertions need context the name cannot carry.
6. Prefer one doc comment on a complex test over inline narration of each step.
7. Import package source through `@/` unless the package documents an exception.
8. Keep fixture helpers inside the test file until a second test file needs them.

## Vitest Setup

1. Add `vitest.config.ts` only when a package has tests.
2. Import the workspace Vitest helper when one exists, and pass only
   package-specific options.
3. The shared config sets the node environment and enables tsconfig
   `paths` resolution.
4. The root `vitest.config.ts` discovers child configs,
   so do not list packages twice.
5. Run the workspace Node test command from the repository root,
   which builds shared configs first.
6. Run a package test only after a workspace build has produced those configs.

The workspace guide lists the exact test command.
