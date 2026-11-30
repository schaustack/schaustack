# Contributing

This package builds itself from source,
so `rolldown.config.ts` imports `../rolldown/src/index.ts` instead of the package name.
`@schaustack/rolldown` uses this package in its own test config,
and a package-name import here would make the workspace build tasks depend on each other.
The relative source import breaks that cycle while still reusing the shared build config.
The README covers usage for consumers, while this file records contributor-only constraints.

## Checks

Run `pnpm build` in this package while iterating.
Run `pnpm test:node` from the repository root to run the workspace test projects.
Run `pnpm gate` from the repository root before handing off a change.
