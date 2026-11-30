# Code

Read this before editing source; the repository is a monorepo for TypeScript and Rust tooling.
Check the target package before assuming conventions.
Existing patterns win over personal preference, so inspect neighboring files first.

## Change Scope

1. Follow patterns already present in neighboring files.
2. Change only what the task requires; skip drive-by refactors.
3. Keep diffs reviewable; split unrelated work into separate commits.
4. Leave formatting, imports, and naming consistent with the file.
5. Remove debug output, temporary files, and dead code before finishing.
6. Wrap comment lines at sentence or clause boundaries, not to fill a width.
7. Keep related statements and top-level items adjacent,
   without a blank line between them.
8. Add a blank line only where a phase change helps, such as setup before a loop.
9. Avoid padding a short function with blank lines;
   dense flow is fine when the code is clear.

## Comment Documentation

1. Skip a doc when the name and code already make usage clear.
2. If the title line is all you can say, omit the doc instead.
3. When a doc is needed, open with a one-line title that introduces the item.
4. Add more than one paragraph below the title, and use several when depth helps.
5. Aim for at least three lines per paragraph,
   and avoid single-sentence paragraphs.
6. Add lists or subtitles when they make a longer explanation easier to scan.
7. Break paragraph lines at clause boundaries the way
   [markdown.md](markdown.md) does.
8. Write public docs for callers and private docs for other maintainers.
9. Spend detail on ambiguous or error-prone code; leave simple APIs undocumented.

## Dependency Choice

1. Never assume a library exists; confirm it in the manifest or existing imports.
2. Prefer standard library and installed packages over new dependencies.
3. Add a dependency only when the task clearly needs it, and say why.
4. Keep runtime and dev dependencies correctly classified.

## Safety Rules

1. Never hardcode secrets, tokens, or credentials in code, tests, or fixtures.
2. Validate input at trust boundaries.
3. Prefer explicit errors over silent fallbacks.

When no convention exists for a choice,
pick the simplest idiomatic option for the language and record the choice in the commit message.
Consistency with the surrounding file beats novelty every time,
because readers learn patterns from neighbors first.
