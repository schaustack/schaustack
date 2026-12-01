# @schaustack/contrib

Contributor guides for SchauStack.
The package holds the scenario guides that `AGENTS.md` and `CONTRIBUTING.md` link to.
Process documentation lives beside the code it governs.

## Guide Set

[contents/index.md](contents/index.md) maps each situation to one guide.
Read only the entry for the current task.
The list below groups the guides by the part of the workflow they cover.

1. `code.md`, `cargo.md`, and `node.md` cover source, Cargo manifests,
   and pnpm conventions.
2. `verify.md`, `git.md`, `commit.md`, and `commit-message.md` cover checks
   and commits.
3. `merge.md`, `squash.md`, and `conflict.md` cover branch integration.
4. `markdown.md`, `tone.md`, and `ask.md` cover prose and unclear requests.
5. `subtask.md`, `editor.md`, and `ai.md` cover follow-ups, editor config,
   and AI practice.

## Reading the Guides

Start at [contents/index.md](contents/index.md) and read only the guide for the current task.
The guides use relative links and assume the repository root.
Read them from a checkout rather than an installed copy.

The package exposes no JavaScript entry point.
The Markdown guide set is the package content.
Read the guides from a checkout rather than an installed copy.
