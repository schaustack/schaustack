# Markdown

Shared rules for markdown guides and prose.
They apply to markdown only, not to TypeScript or Rust source.
Commit messages follow [commit-message.md](commit-message.md),
which overrides the wrapping rules here so each paragraph stays on one line.

## Line Breaks

1. Keep lines within 100 characters, counting markdown syntax and links.
2. Break after a sentence, and after a semicolon inside a long sentence.
3. Keep one sentence or complete clause per line, even when the line is short.
4. A paragraph may mix short and long lines;
   complete meaning matters more than even width.
5. Never split a phrase just to approach the limit; a ragged right edge is fine.
6. Never end a line with only one or two words.

## Paragraphs

1. Aim for at least three lines per paragraph, up to about nine.
2. Avoid a paragraph shorter than three lines or one with only a single sentence.
3. Split when a paragraph starts a second idea.
4. Prefer short, direct sentences over long subordinate clauses.
5. Let the paragraph end where the thought ends, not at a fixed line count.

## Headings

1. Use one `#` title at the top of every document.
2. Continue with `##`, and avoid levels deeper than `###`.
3. Keep a heading concrete while still naming the content it covers.
4. Avoid abstract one-word titles that could fit many sections, such as `Routing`;
   prefer a concrete noun phrase, and let the title run longer when that helps.

## Lists

1. Prefer ordered lists; use unordered lists only when order carries no meaning.
2. Keep lists between three and nine items.
3. Switch to unordered when a list clearly needs more than nine items.
4. Keep each item within one line and one idea.
5. Move explanation into a paragraph after the list.
