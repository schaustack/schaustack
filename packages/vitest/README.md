# @schaustack/vitest

Shared Vitest configuration for libraries and command-line packages.
It supplies the defaults every package test setup repeats,
so each package config file stays focused on its own options.

## Usage

```ts
import { defineConfig } from "@schaustack/vitest"

export default defineConfig()
```

Vitest resolves TypeScript `paths` from the package tsconfig, so tests import source
through the `@` alias without a hand-maintained mapping.
Pass `root` only when the config should use a project directory other than its own.
Vitest 5 or later is required; the package declares it as a peer dependency.

## Defaults

- `test.environment` is `node`.
- `resolve.tsconfigPaths` is `true`.

Test files are discovered by the Vitest defaults,
so a single-source test can sit beside its source file,
and a multi-file behavior test can use `tests`.

Any option in the package config overrides the matching shared default.

## Building

Run the package `build` script to generate `out`, then the `test` script to verify it.
Run `pnpm build` from the repository root before running the workspace test command,
because package test configs load the built shared packages.
