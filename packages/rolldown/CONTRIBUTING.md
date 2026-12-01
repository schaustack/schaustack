# Contributing

This package builds itself from source,
so `rolldown.config.ts` imports `./src/index.ts` directly instead of the package name.
Keep relative imports between files under `src`,
because the config loader reads those files before the package output exists.
Other packages map `@/*` to their source root and should use that alias for source imports;
this package is the exception.

Avoid that alias in source files here, even for type-only imports,
so the self-hosted build has one import rule.
The README covers usage for consumers, while this file records contributor-only constraints.

## Checks

Run `pnpm build` from the repository root, then `pnpm test` in this package while iterating.
Run `pnpm gate` from the repository root before handing off a change.
The build loads the source through the config, so a broken relative import fails there first.
