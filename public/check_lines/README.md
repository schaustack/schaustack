# check_lines

Check source file line width and line count from a `.lines.toml` config.
The default limit is 100 columns and 300 lines per file.
Every git-visible file is checked, including JSON, YAML, TOML, and Markdown.
Both limits are configurable, and a file can raise its own limits with a comment.
The crate ships a Rust command and a napi-rs binding for Node callers.

## Usage

Run the Rust command from the repository root.
It finds `.lines.toml` by walking up from the current directory.

```sh
pnpm lines
```

Run the Node command instead when the addon is already built.

```sh
pnpm lines:napi
```

Pass a different root or config file when needed.

```sh
check-lines --root packages/rolldown --config .lines.toml
```

The command exits with `0` when every checked file passes and `1` when any file
has a width or count issue. Failures print the file, rule, offending line, actual
size, and configured limit.

## Config File

`.lines.toml` lives at the root of the tree to check.
Top-level `width` and `count` are defaults for every rule.
A top-level `exclude` list applies to every file and is usually all you need.
Each optional `[[config]]` entry may override the limits and add its own
`include` and `exclude` glob lists. The first matching config wins.

```toml
width = 100
count = 300

exclude = ["**/Cargo.lock", "**/pnpm-lock.yaml"]

[[config]]
name = "generated"
include = ["**/generated/**"]
width = 120
count = 400
```

An empty `include` list matches every file, so the default needs no include.
An empty `exclude` list adds no extra excludes for that rule.
Patterns match paths relative to the scan root and use `literal_separator`,
so `*` stays inside one path segment and `**` crosses directories.

Node modules, the Rust target directory, `.git`, `out`, and `dist` are always
skipped. Cargo and pnpm lockfiles are skipped as well, along with other common
lockfiles. The built-in skips apply before config rules, so a rule cannot
re-include them. JSON, YAML, and TOML files are checked like every other file,
except for those lockfiles.

## Per-File Limits

A special file can raise its own limits with a comment directive.
Use `width:<N>` and `count:<N>` in the same comment.
Directives only raise limits; they never make a file stricter than its rule.
The file extension selects the comment syntax, so markers inside strings or
Markdown code fences are not treated as directives.

```rust
// width:120 count:500
```

These comment forms are recognized:

1. `//` line comments.
2. `/* ... */` block comments, including multi-line blocks.
3. `<!-- ... -->` HTML comments.
4. `#` line comments.

A multi-line block comment can put the directive on its own line.

```ts
/*
 * width: 140
 * count: 50
 */
```

## Node Binding

The crate exposes `checkLines(options)` and `runCli(args)` as promises.
The addon runs the same async check as the Rust command.
The check lists git-visible files by default and falls back to a directory walk.
It is async by default and uses the smol runtime internally.

```ts
import { checkLines } from "check-lines"

const result = await checkLines({ root: process.cwd() })
console.log(result.checked, result.failed, result.issues)
```

Build the native addon and generated loader once from the package root.

```sh
pnpm build:self
```

The loader and declarations are written to `out` and resolved through `exports`.

## Review Gate

The repository review group runs the Rust command after the node and Rust checks.
`pnpm gate` therefore fails when any source file exceeds its width or count limit,
before tests run.

## Building and Testing

Run `cargo test -p check_lines` from the workspace root.
Run `cargo clippy -p check_lines --all-targets -- -D warnings` for the lint gate.
Run `pnpm review:lines` to check the repository against `.lines.toml`.
