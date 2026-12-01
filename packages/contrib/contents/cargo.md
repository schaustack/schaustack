# Cargo

Read this before touching Cargo manifests, crates, or TOML formatting.
The repository is a Cargo workspace that publishes crates beside Node packages.
The manifest rules below keep crate metadata, versions, and dependencies consistent.

## Crate Layout

1. `crates/xxx` publishes as `schaustack_xxx`.
2. `public/xxx_xx` publishes as `xxx_xx`.
3. Only `crates/*` may use a glob in `members`,
   because a `public` directory may not be a crate.
4. List every `public` crate in `members` one by one.
5. A `public/xxx_xx` crate may also ship a Node binding named `xxx-xx`;
   see [node.md](node.md).

## Workspace Rules

1. Keep `resolver = "3"` in `[workspace]` and `edition = "2024"` in
   `[workspace.package]`.
2. Inherit `edition` with `edition = { workspace = true }`.
3. Omit `rust-version`; edition `2024` already requires Rust 1.85.
4. Set `version` in each crate, starting at `0.0.0`,
   so crates release independently.
5. Order `[package]` fields as name, description, version, edition, then the rest.
6. Reuse `[workspace.dependencies]` entries with `dep = { workspace = true }`.
7. Prefer the latest compatible version for each dependency.
8. Add `public` members one by one when each crate appears, never as a glob.

## Required Checks

1. Run `pnpm fmt:rust` to format and `pnpm review:rust` to check formatting
   and Clippy.
2. Clippy runs with `-D warnings`, so warnings fail the review.
3. TOML is formatted by oxfmt through `pnpm fmt:node` and `pnpm review:node`.
