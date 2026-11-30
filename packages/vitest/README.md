# @schaustack/vitest

Shared Vitest configuration for libraries and command-line packages.
It supplies the defaults every package test setup repeats,
so each package config file stays focused on its own options.

## Usage

```ts
import { defineConfig } from "@schaustack/vitest"

export default defineConfig({
  root: import.meta.dirname,
})
```

The package root is required because tests import source through the `@` alias.
Passing `import.meta.dirname` makes the alias and test paths resolve from the package directory,
whether the tests run through a package script or through the workspace root config.
Vitest 5 or later is required; the package declares it as a peer dependency.

## Defaults

- `test.environment` is `node`.
- `@` resolves to `<root>/src`.

Test files are discovered by the Vitest defaults,
so a single-source test can sit beside its source file and a multi-file behavior test can use `tests`.

Any option in the package config overrides the matching shared default.
An object alias is merged with the source alias, so a package can add its own prefixes.
An alias array is kept as written and gains the source alias unless it already defines `@`.

## Building

Run the package `build` script to generate `out`, then the `test` script to verify it.
Run `pnpm build` from the repository root before running the workspace test command,
because package test configs load the built shared packages.
