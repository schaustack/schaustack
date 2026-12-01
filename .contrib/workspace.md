# Workspace

SchauStack is a pnpm and Cargo monorepo for small TypeScript and Rust tools.
One workspace holds publishable packages, crates, and shared build tools.
Read this before changing repository structure, naming, or root configuration.

## Top-Level Map

1. `packages/*` holds public npm packages named `@schaustack/*`.
2. `public/*` holds public npm packages and Rust crates named without a scope.
3. `examples/*` holds private example packages named `@schaustack/example-*`.
4. `crates/*` holds Rust crates named `schaustack_*`.
5. `public/contrib_guides/contents` is the shared guide source for the ecosystem.
6. `.contrib` holds the generated and workspace guide layers.

## Package and Crate Naming

1. `packages/xxx` publishes as `@schaustack/xxx`.
2. `public/xxx-xx` publishes as `xxx-xx`.
3. `examples/xxx` stays private as `@schaustack/example-xxx`.
4. `crates/xxx` publishes as `schaustack_xxx`.
5. `public/xxx_xx` publishes as `xxx_xx`.
6. A `public/xxx_xx` crate may ship a Node binding named `xxx-xx`.
7. List every `public` crate in `members` one by one.
8. Only `crates/*` may use a glob in `members`.
9. A command entry under `bin/` uses the command name, such as `bin/xxx.js`.

## Generated Paths

1. `.contrib/builtin` is written by `pnpm guides` and ignored by git.
2. `.commit` is the generated handoff message and is ignored by git.
3. `out` is Node build output, and `target` is Rust build output.
4. `node_modules/.build_pnpm_workspace` stores build cache checksums.
5. `.contrib` root files are workspace guides and are tracked.

## Root Configuration

1. `pnpm-workspace.yaml` lists workspace globs and named dependency catalogs.
2. `Cargo.toml` lists crate members, the edition, and shared dependencies.
3. `.oxfmtrc.json` controls Oxfmt and skips lockfiles and generated guides.
4. `.oxlintrc.json` enables type-aware linting and ignores generated guides.
5. `.lines.toml` sets line, title, and list limits and excludes builtin.
6. `vitest.config.ts` discovers child Vitest configs through the pnpm graph.
7. `.vscode` settings are human-owned and never rewritten.

## Shared Build Tools

1. `@schaustack/rolldown` provides the package Rolldown configuration.
2. `@schaustack/vitest` provides the shared Vitest defaults.
3. `@schaustack/tsconfig` provides the TypeScript templates.
4. `contrib-guides` writes the shared guide layer.
5. `build-pnpm-workspace` builds packages in dependency order.
6. `check-lines` enforces the line and list limits.

## Where to Read Next

1. Read [index.md](index.md) for routing across shared and workspace guides.
2. Read [AGENTS.md](../AGENTS.md) for agent rules and workspace commands.
3. Read [CONTRIBUTING.md](../CONTRIBUTING.md) for the human workflow.
