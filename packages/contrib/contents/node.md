# Node

Read this before touching pnpm packages, manifests, or Node tooling.
The repository is a pnpm workspace that publishes public packages beside Rust crates.

## Layout

1. `packages/xxx` publishes as `@schaustack/xxx`.
2. `public/xxx-xx` publishes as `xxx-xx`.
3. Every package except the workspace root is public and sets `publishConfig.access` to `public`.
4. A `public/xxx_xx` Rust crate may ship a Node binding named `xxx-xx` beside it.

## Builds

1. Build node packages with Rolldown.
2. Emit ESM, CommonJS, and declarations, each with source maps.
3. Write build output to `out`, never `dist`.

## Manifests

1. Set `"type": "module"` on every package.
2. Omit Node and pnpm version fields; the workspace uses the caller's toolchain.
3. Add a dependency to a catalog only when more than one package needs it.
4. A cataloged dependency is referenced as `catalog:dep`, `catalog:dev`, or `catalog:peer`.
5. Keep a dependency used by a single package in that package's manifest.

## Checks

1. Run `pnpm fmt:node` to write formatting and `pnpm review:node` to check it.
2. Oxfmt handles node, Markdown, YAML, TOML, and editor config.
3. Oxlint keeps its defaults and adds the import, JSDoc, node, promise, and vitest plugins.
4. Warnings fail the review because `.oxlintrc.json` sets `options.denyWarnings`.
5. Keep root-only tooling in the root manifest; catalog a dependency once a second package needs it.
