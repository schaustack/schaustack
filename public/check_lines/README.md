# check_lines

Check source file line width, line count, title width, list item width,
and list item counts from a `.lines.toml` config.
The default limits are 100 columns, 300 lines, 65 characters per title,
80 characters per list item, and 3 to 9 items per ordered list.
Unordered list count checks are disabled by default.
Every git-visible file is checked, including JSON, YAML, TOML, and Markdown.
Every limit is configurable, and a file can raise its own limits with a comment.
The crate ships a Rust command and a napi-rs binding for Node callers.

## Usage

`cargo install check_lines` provides the `check-lines` command
(`check-lines.exe` on Windows).
On Windows, Cargo may warn about a PDB output filename collision because the
hyphenated bin name normalizes to the snake_case lib target name.
The warning only affects debug symbols and does not change the built binary.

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
has an issue. Failures print the file, rule, offending line, actual size or
count, and configured limit.

## Config File

`.lines.toml` lives at the root of the tree to check.
Top-level `width`, `count`, `title`, and `list` are defaults for every rule.
List count checks use `ordered_list` and `unordered_list` booleans plus their
`_min` and `_max` item bounds. Set a boolean to `false` to disable that check.
A top-level `exclude` list applies to every file and is usually all you need.
Optional `[[comments]]` entries configure comment markers; see the next section.
Each optional `[[config]]` entry may override the limits and add its own
`include` and `exclude` glob lists. The first matching config wins.

```toml
width = 100
count = 300
title = 65
list = 80

ordered_list = true
ordered_list_min = 3
ordered_list_max = 9
unordered_list = false
unordered_list_min = 3
unordered_list_max = 9

exclude = ["**/Cargo.lock", "**/pnpm-lock.yaml"]

[[config]]
name = "generated"
include = ["**/generated/**"]
width = 120
count = 400
title = 90
list = 120
unordered_list = true
unordered_list_min = 2
unordered_list_max = 6
```

An empty `include` list matches every file, so the default needs no include.
An empty `exclude` list adds no extra excludes for that rule.
Patterns match paths relative to the scan root and use `literal_separator`,
so `*` stays inside one path segment and `**` crosses directories.
Two top-level booleans relax that matching and both default to `true`:

1. `nested` treats every pattern as if it started with `**/`, so `README.md`
   matches a root or nested file and `*` matches every file.
2. `case_insensitive` matches paths without regard to letter case.
3. Both relaxations also apply to `exclude` and `[[comments]]` include patterns.

Set either boolean to `false` for strict, case-sensitive matching.

```toml
nested = true
case_insensitive = true

[[config]]
name = "readme"
include = ["README.md"]
count = 500
```

Node modules, the Rust target directory, `.git`, `out`, and `dist` are always
skipped. Cargo and pnpm lockfiles are skipped as well, along with other common
lockfiles. The built-in skips apply before config rules, so a rule cannot
re-include them. JSON, YAML, and TOML files are checked like every other file,
except for those lockfiles.

## Comment Markers

Comment docs need markers before the checker can see headings and list items.
A `[[comments]]` entry pairs `include` globs with line prefixes and block pairs.
User entries are read before the built-in defaults,
so a matching entry extends or overrides a default for the same file type.
An empty `include` list matches every file,
and empty marker lists disable comment checking for the matching files.

```toml
[[comments]]
include = ["**/*.py"]
line = ["#"]

[[comments]]
include = ["**/*.vue"]
line = ["//"]
block = [["/*", "*/"], ["<!--", "-->"]]
```

Built-in markers cover these file types:

1. Rust: line `//` and block `/* ... */`.
2. Node: the same markers for `js`, `jsx`, `ts`, `tsx`, `mjs`, `cjs`, `mts`, and
   `cts`.
3. JSON: line `//` and block `/* ... */` for `json`, `jsonc`, and `json5`.
4. YAML: line `#` for `yaml` and `yml`.
5. TOML: line `#`.
6. Properties: line `#` and `!`.
7. Ignore files: line `#` for any `.xxxignore` file.
8. HTML: block `<!-- ... -->` for `html` and `htm`.

Markdown is special and ignores the comment table because it is read directly.
Other file types have no comment markers until a `[[comments]]` entry adds them.

## Titles and Lists

Markdown files are checked directly for titles and list items.
A title is any ATX heading from `#` through `######`, so subtitles count too.
A list item starts with `-`, `*`, `+`, or an ordered marker such as `1.` or `1)`.
The measured width is the heading or item text without its marker.
Fenced code blocks are skipped because their contents are examples, not prose.

Other files contribute their comment docs.
The configured markers are removed first, then the same title and list rules apply.
Leading line prefixes and block comments from the matching entry are recognized.
Only a comment at the start of a line is a doc line, so a trailing comment after
code is ignored.
In a `#` comment line the marker is removed first,
so `# # Title` becomes the title `# Title`.

Because comment docs use the same markdown rules,
a Rust doc comment like the following is checked for both widths:

```rust
/// # A short title
/// - a list item that stays within the configured width
```

## List Counts

Consecutive list items of the same kind form one list.
Ordered lists are checked by default and must contain 3 to 9 items.
Unordered lists are not counted by default; set `unordered_list = true` to check them.
Nested items belong to their own list, so they do not count toward the parent list.
A list below its minimum reports the minimum as the limit,
and a list above its maximum reports the maximum.
Both list kinds accept their own `_min` and `_max` bounds,
and setting the boolean to `false` disables that count check for a rule.

## Per-File Limits

A special file can raise its own limits with a comment directive.
Use `width:<N>`, `count:<N>`, `title:<N>`, and `list:<N>` in the same comment.
Directives only raise limits; they never make a file stricter than its rule.
Markdown reads directives from HTML comments only, so markers inside code
fences are ignored.
Every other file uses the markers from its matching `[[comments]]` entry,
while quote tracking keeps markers inside strings from matching.

```rust
// width:120 count:500
```

These built-in comment forms are recognized:

1. `//` line comments, including `///` and `//!`.
2. `/* ... */` block comments, including `/** ... */`, `/*! ... */`,
   and multi-line blocks.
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
