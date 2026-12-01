# Index

Map of shared scenario to guide.
Read [invariants.md](invariants.md) first, then load only the entry for the task.
Read [git.md](git.md) and its scenario guide before any command that changes
repository state; a request is not permission to act.
Classify the request verb first: `merge`, `squash`, or `commit` selects its guide
before the first git command, and a bare `git merge` is never allowed.
Every guide stays short and covers one situation.
Workspace-specific guides live in the parent `.contrib` directory and route there.

## Layout and Tooling

- pnpm packages and manifests: [node.md](node.md).
- Cargo workspace and manifests: [cargo.md](cargo.md).

## Source and Verification

- Editing source: [code.md](code.md).
- Checking a change before reporting: [verify.md](verify.md).

## Testing

- Node and Vitest tests: [node-test.md](node-test.md).
- Rust tests: [cargo-test.md](cargo-test.md).

## Commit and Branch Workflow

- Changing repository state: [git.md](git.md).
- Preparing a commit: [commit.md](commit.md).
- Writing a commit message: [commit-message.md](commit-message.md).
- Merging a branch: [merge.md](merge.md).
- Squashing commits: [squash.md](squash.md).
- Resolving conflicts: [conflict.md](conflict.md).

## Prose and Collaboration

- Writing markdown prose: [markdown.md](markdown.md).
- Choosing language or voice: [tone.md](tone.md).
- Unclear or doubtful request: [ask.md](ask.md).
- Narrow follow-up in a subtask: [subtask.md](subtask.md).
- Human-facing AI practice: [ai.md](ai.md).
- Editor configuration ownership: [editor.md](editor.md).

## Setup

- Installing the guide system in a new project: [bootstrap.md](bootstrap.md).
