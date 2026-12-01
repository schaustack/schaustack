# @schaustack/tsconfig

Shared TypeScript configuration templates for SchauStack packages.
Each template carries the compiler options for one scenario,
so a package extends a file instead of copying settings that later drift.
The package publishes JSON only and exposes no JavaScript entry point.

## Templates

1. `tsconfig.base.json` sets the target, module resolution, strictness,
   and no-emit policy.
2. `tsconfig.web.json` extends base and adds browser libraries
   with no ambient types.
3. `tsconfig.node.json` extends base and adds Node type definitions for code that
   runs in Node.
4. `tsconfig.lib.json` extends node and adds declaration settings for
   Rolldown packages.

Templates live under `src` as `tsconfig.*.json` files.
The wildcard export maps `@schaustack/tsconfig/xxx` to `src/tsconfig.xxx.json`,
so `@schaustack/tsconfig/lib` resolves to `src/tsconfig.lib.json`.
Keep `paths` in the consuming package.
A relative path in a shared template resolves from the template location,
so an alias such as `@/*` would point at the template directory rather than the package source.
The same rule keeps each package in control of the imports it resolves.

## Usage

Add `@schaustack/tsconfig` to the package `devDependencies`.
Extend the template that matches the package scenario.
Set the package `paths` and `include` beside the `extends` field.

```json
{
  "extends": "@schaustack/tsconfig/lib",
  "compilerOptions": {
    "paths": {
      "@/*": ["./src/*"]
    }
  },
  "include": ["src", "tests", "*.config.ts"]
}
```

Run a type check through the package `tsconfig.json` after changing a template,
because the templates are data and cannot validate themselves.
A broken template surfaces when the next package extends it,
so the check belongs to the change that edits the template.
