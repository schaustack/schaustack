# Node

Read this before touching pnpm packages, manifests, or Node tooling.
The rules below keep package manifests, TypeScript settings, and builds consistent.
A workspace guide covers package names and directory layout for a specific repository.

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

1. Extend a shared config template when the workspace provides one.
2. Map `@/*` to `./src/*` in every package `tsconfig.json`.
3. Keep the mapping in the package file rather than the shared template.
4. Use the latest stable TypeScript release.

The shared template keeps target and strictness aligned as packages are added.
A relative path in a shared template resolves from the template location,
so `@/*` would point at the template directory instead of the package source.
The alias gives source imports a stable prefix and keeps type resolution on the source root.

## Build Output

1. Build node packages with Rolldown when the workspace standardizes on it.
2. Emit ESM, CommonJS, and declarations, each with source maps.
3. Write build output to `out`, never `dist`.
4. Call the workspace build command from child `build` scripts.
5. Keep the root bootstrap command separate from the package build.

Build output is generated, so it stays out of review and out of version control.
A workspace that ships a native addon lists its loader and declarations with the
same output rule, so consumers resolve one predictable directory.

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

1. Run the workspace formatter and linter for Node before reporting a change.
2. Keep root-only tooling in the root manifest.
3. Catalog a dependency once a second package needs it.

The workspace guide lists the exact commands; this guide only defines the shape.
