# @schaustack/rolldown

Shared Rolldown configuration for libraries and command-line packages.
It expands a short entry list into the repeated builds a publishable package needs,
so each package keeps one config file instead of copying output settings three times.

## Usage

```ts
import { defineConfig } from "@schaustack/rolldown"

export default defineConfig({
  lib: ["index", "utils/math"],
  bin: ["cli"],
})
```

The example emits ESM, CommonJS, and declarations for both library entries,
plus one command build whose format follows the package type.
Rolldown 1 or later is required; the package declares it as a peer dependency.

## Manifest

The config reads `package.json` from the current working directory by default.
Pass a manifest imported from the config file when the working directory is not the package root,
or pass a path relative to `root`.
The exported `PackageJson` type describes the fields the configuration reads.

```ts
import { defineConfig } from "@schaustack/rolldown"
import pkg from "./package.json" with { type: "json" }

export default defineConfig({
  packageJson: pkg,
  lib: ["index"],
})
```

## Entries

Each entry is a source file plus the name used for its output.
A bare name such as `index` or `utils/math` resolves to `src/index.ts` or `src/utils/math.ts`.
A path that starts with `.`, carries a file extension, or is absolute
resolves from the package root.
The object form `{ input, name }` overrides the derived name when the output should differ.
Library entry names also name declaration files,
and every name must be unique across `lib` and `bin`.

## Output

For a `"type": "module"` package, library ESM uses `.js` and CommonJS uses `.cjs`.
For a package with `"type": "commonjs"` or no type, library ESM uses `.mjs` and CommonJS uses `.js`.
Declarations always use `.d.ts`, and every artifact lands under `out` by default.
Command entries emit only one format: ESM for module packages and CommonJS for commonjs packages.
A command named `cli` therefore writes `out/cli.js`, which the manifest `bin` field should point at.
Entry names stay stable, while shared chunks write to `out/chunks/[hash].js`
and assets write to `out/assets/[hash][extname]`;
`chunkFileNames` and `assetFileNames` change those patterns.
Source maps and minification are written by default, and `minify: false` skips minification.

## Externals

Every name in `dependencies`, `peerDependencies`, and `optionalDependencies` stays external.
`devDependencies` stay bundleable because they do not ship to consumers.
Package subpaths and Node builtin modules are external as well, including the `node:` prefix.
Pass `external` to add exact strings or regular expressions when a build imports something else.

## TypeScript

Rolldown reads the package tsconfig by default, so source imports that use `paths`
resolve during the build. Set `tsconfig` to a path or `false` to change it.

## Options

- `packageJson`: parsed manifest or a path; defaults to `<root>/package.json`.
- `root`: package root for entry and manifest resolution;
  defaults to `process.cwd()`.
- `lib`: library entries that emit ESM, CommonJS, and declarations.
- `bin`: command entries that emit one format.
- `outDir`: output directory; defaults to `out`.
- `chunkFileNames`: shared chunk names; defaults to `chunks/[hash].js`.
- `assetFileNames`: asset names; defaults to `assets/[hash][extname]`.
- `sourcemap`: write source maps; defaults to `true`.
- `minify`: minify JavaScript output; defaults to `true`.
- `platform`: expected runtime platform; defaults to `node`.
- `tsconfig`: read the package tsconfig; defaults to `true`, or pass a path.
- `dts`: declaration options, or `false` to skip declaration output.
- `external`: extra external matchers.
- `plugins`: plugins for the JavaScript builds.
- `inputOptions` and `outputOptions`: advanced Rolldown options merged into
  every build.

## Building

Run the package `build` script to generate `out`, then the `test` script to verify it.
The package builds itself through `defineConfig`,
so the local config also serves as a usage example.
