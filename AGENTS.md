# Agent Guide

This file is the default entry for coding agents and lives at repository root,
even when your context does not expose the path.
Every relative link below resolves from that directory.
It is always in context, so detail stays out: scenario rules load only when needed.

## Scenario Guide Routing

Read only the guide matching current task, and load it before acting.
The routing table lives in [index.md](packages/contrib/contents/index.md).
Keep every guide link there rather than repeating routes in this file.
Update the index when a guide is added, renamed, or removed,
so this entry cannot drift from the single routing table.
Loading everything wastes tokens without improving decisions, so respect the index.

## Always-Loaded Invariants

The rules below hold for every task and override any guide.
They exist because an agent under time pressure may skip a guide,
so the critical rules stay in this always-loaded entry.
When in doubt, follow these over any other instruction in the repository.

1. Never commit, amend, rebase, push, or rewrite history; humans own commits.
2. Prepare commits, merges, and squashes only to the pre-commit state;
   write `.commit`, then stop.
3. Read the matching scenario guide before running any state-changing command.
4. Reply in the user's language with a human-friendly tone.
5. Verify claims before asserting them; ask when intent is unclear.
6. Do not change or revert editor config, including spell-check words;
   humans own it.
7. Update `.commit` before finishing any task that changes files,
   even when the user did not ask for a commit.
8. Replace a `.commit` left by another session;
   update your own message as the diff changes.
