# Commit Message

Read this before writing any commit message, including a merge or squash message.
Produce exactly one message for the pending change and write it to `.commit`.
Produce it by default after any file-changing task, even when the user did not ask for a commit.
The staging and handoff rules live in [commit.md](commit.md);
the user reviews the file and runs `git commit -F .commit` themselves.

## Message Format

1. Open with a title shaped like `feat(scope): summary`.
2. Use lowercase throughout the title, including language and tool names.
3. Omit trailing period and leading `#` from the title.
4. Omit filler verbs such as `add`; state the change directly.
5. Add an ordered list for multi-aspect changes: one title-shaped line per aspect.
6. Explain motivation and reasoning in plain paragraphs;
   the reader already sees the diff.
7. Put each paragraph on a single unbroken line, even past 100 characters.
8. Insert `##` sections only when design reasoning needs several parts.

The example below shows the shape.
Its motivation paragraph names the missing process, and its section explains one design choice.
Real messages usually spend more space on reasoning, so this example stays deliberately small.

```text
docs(contrib): contributor guide system

1. docs(contrib): agent entry with lazy routing
2. docs(contrib): per-scenario guides under public/contrib_guides/contents

No shared rules existed, so each contributor invented a private process for the same work.

## Lazy Routing

A small always-loaded entry keeps context cheap while scenario guides stay atomic.
```

## Message Content

Lead with why: state the problem that forced the change,
why the previous state was inadequate, and what happens if nothing changes.
Then explain design: rejected alternatives, remaining tradeoffs, and accepted risk.
Infer user intent boldly;
the user reviews the message and corrects wrong guesses before committing,
so timidity costs more than error.
Skip trivia such as spelling-rule or formatting-only tweaks;
they add noise without explaining intent.

Do not add a verification section or claim that the gate passes.
The gate is a required handoff step, so the message records intent rather than checks.
Verification stays in the completion report, where it explains what ran for this task.

## Message Variants

A merge commit keeps this structure but uses an unordered list and a normal type;
[merge.md](merge.md) describes the differences.
A squash message keeps this structure unchanged;
[squash.md](squash.md) describes how to fuse the intent.

## Diff Inspection

1. Run `git status` and `git diff` to find every change,
   including manual edits outside session.
2. Read changed files when the diff does not reveal intent.
3. Fold manual edits into the message with an inferred purpose.
4. Avoid any command that commits or alters repository state while preparing
   the message.
5. Replace a message left by another session with one derived from the
   current diff.
6. Update a message this session wrote when the diff changes.
