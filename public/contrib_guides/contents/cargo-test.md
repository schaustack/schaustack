# Cargo Test

Read this before adding or moving a Rust test.
Tests are evidence for behavior that code review cannot establish cheaply.
They are not a quota, so a crate without a worthwhile test keeps no test module.

## When to Test

1. Add a test only when the logic is complex or hard to follow in review.
2. Target error-prone branches, such as parsing, fallback, and boundary handling.
3. Validate higher-level behavior that several modules must agree on.
4. Skip a test when a short proof from the code settles the question.
5. Keep the suite small enough that every test earns its maintenance cost.

## File Layout

1. For one module, add `#[cfg(test)] mod tests` at the end of that module.
2. For behavior spanning several modules, use `tests/xxx.rs`.
3. Name the test after the behavior, not the internal helper it happens to call.
4. Keep the name a short, concrete phrase; it should still say what changes.
5. Add a doc comment when setup or assertions need context the name cannot carry.
6. Prefer one doc comment on a complex test over inline narration of each step.
7. Reach private helpers through the module test,
   and public API through integration tests.
8. Keep fixtures local until a second test module needs them.

## Running

1. Run `cargo test --workspace` or the workspace Rust test command.
2. Run `cargo test -p <crate>` inside a crate while iterating.
3. Keep test output free of warnings; Clippy warnings fail when denied.

The workspace guide lists the exact test command.
