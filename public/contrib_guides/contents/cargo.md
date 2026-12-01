# Cargo

Read this before touching Cargo manifests, crates, or TOML formatting.
The rules below keep crate metadata, versions, and dependencies consistent.
A workspace guide covers crate names and directory layout for a specific repository.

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

## Crate Layout

1. Keep each crate manifest at the crate root.
2. List public members one by one when the workspace does not use a glob.
3. Add a member when the crate appears rather than reserving paths early.

The workspace guide names the crates and lists the allowed member globs.

## Required Checks

1. Run the workspace formatter for Rust before reporting a change.
2. Run Clippy with warnings denied when the workspace config sets it.
3. TOML is formatted by the workspace Node formatter when it covers TOML.
