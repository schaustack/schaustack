# Node

Read this before touching pnpm packages, manifests, or Node tooling.
The repository is a pnpm workspace that publishes public packages beside Rust crates.
The rules below keep package manifests, TypeScript settings, and builds consistent.

## Package Layout

1. `packages/xxx` publishes as `@schaustack/xxx`.
2. `public/xxx-xx` publishes as `xxx-xx`.
3. Every package except the workspace root is public and sets
   `publishConfig.access` to `public`.
4. A `public/xxx_xx` Rust crate may ship a Node binding named `xxx-xx` beside it.
5. A command entry under `bin/` uses the command name, such as `bin/xxx.js`,
   and the manifest `bin` points at it.

## Code Style

Inline the body of an `if` or `for` when it is a single statement and fits within the line width.
The inline form keeps short branches visually attached to their condition.
Add braces when the inline form would exceed the line width.
Use braces as well when the body needs more than one statement.

Name global constants in camelCase, even when they are module-level values.
Uppercase snake case is not used for these bindings.
Use a descriptive name that matches the value's role rather than its type.
Keep the same naming rule for exported and private constants.

Prefer `type` over `interface` when either can express the same shape.
Use `interface` only when declaration merging or extension behavior requires it.
Keep the choice consistent within a file.
Review neighboring declarations before introducing the other form.

## TypeScript Configuration

1. Prefer a shared template from `@schaustack/tsconfig` over restating
   compiler options.
2. Pick `tsconfig.base.json`, `tsconfig.node.json`,
   or `tsconfig.lib.json` by package kind.
3. Map `@/*` to `./src/*` in every TypeScript `tsconfig.json`.
4. Keep the mapping in the package tsconfig rather than a shared template.
5. Use the latest stable TypeScript release.

The shared template keeps target and strictness aligned as packages are added.
A relative path in a shared template resolves from the template location,
so `@/*` would point at the template directory instead of the package source.
The alias gives source imports a stable prefix and keeps type resolution on the source root.

## Build Output

1. Build node packages with Rolldown.
2. Emit ESM, CommonJS, and declarations, each with source maps.
3. Write build output to `out`, never `dist`.
4. Build a napi-rs addon with its CLI, which emits the loader and declarations
   to `out`.
5. Call `build-pnpm-workspace` from child `build` scripts;
   the root uses the Rust command to bootstrap.
6. Use `pnpm build:napi` at the root to validate the workspace build through the
   Node command.

## Package Manifests

1. Set `"type": "module"` on every package.
2. Omit Node and pnpm version fields; the workspace uses the caller's toolchain.
3. Expose entry points only through `exports`; omit `main`, `module`, and `types`.
4. Add a dependency to a catalog only when more than one package needs it.
5. A cataloged dependency is referenced as `catalog:dep`, `catalog:dev`,
   or `catalog:peer`.
6. Keep a dependency used by a single package in that package's manifest.
7. Prefer the latest stable compatible version for every dependency.

## Required Checks

1. Run `pnpm fmt:node` to write formatting and `pnpm review:node` to check it.
2. Oxfmt handles node, Markdown, YAML, TOML, and editor config.
3. Oxlint keeps its defaults and adds the import, JSDoc, node, promise,
   and vitest plugins.
4. Warnings fail the review because `.oxlintrc.json` sets `options.denyWarnings`.
5. Keep root-only tooling in the root manifest;
   catalog a dependency once a second package needs it.
