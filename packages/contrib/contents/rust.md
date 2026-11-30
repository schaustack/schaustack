# Rust

Read this before touching Cargo manifests, crates, or TOML formatting.
The repository is a Cargo workspace that publishes crates beside Node packages.

## Layout

1. `crates/xxx` publishes as `schaustack_xxx`.
2. `public/xxx_xx` publishes as `xxx_xx`.
3. Only `crates/*` may use a glob in `members`, because a `public` directory may not be a crate.
4. List every `public` crate in `members` one by one.
5. A `public/xxx_xx` crate may also ship a Node binding named `xxx-xx`; see [node.md](node.md).

## Workspace

1. Keep `resolver = "3"` in `[workspace]` and `edition = "2024"` in `[workspace.package]`.
2. Declare `version`, `edition`, and `rust-version` once in `[workspace.package]`.
3. Inherit each field with `field.workspace = true` instead of repeating its value.
4. Reuse `[workspace.dependencies]` entries with `dep.workspace = true`.
5. Add `public` members one by one when each crate appears, never as a glob.

## Checks

1. Run `pnpm fmt:rust` to format and `pnpm review:rust` to check formatting and Clippy.
2. Clippy runs with `-D warnings`, so warnings fail the review.
3. TOML is formatted by oxfmt through `pnpm fmt:node` and `pnpm review:node`.
