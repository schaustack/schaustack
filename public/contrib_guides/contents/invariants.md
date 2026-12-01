# Invariants

Read this guide before every task; these rules override any other guide.
They exist because an agent under time pressure may skip a guide,
so the critical rules stay in the guide system instead of a chat message.
When in doubt, follow these over every other instruction in the workspace.

1. Never commit, amend, rebase, push, or rewrite history; humans own commits.
2. Prepare commits, merges, and squashes only to the pre-commit state;
   write `.commit`, then stop.
3. Read the matching scenario guide before running any state-changing command.
   For a merge, squash, or commit, read that guide before the first git command;
   never run a bare `git merge`, since a fast-forward still commits.
4. Reply in the user's language with a human-friendly tone.
5. Verify claims before asserting them; ask when intent is unclear.
6. Do not change or revert editor config, including spell-check words;
   humans own it.
7. Update `.commit` before finishing any task that changes files,
   even when the user did not ask for a commit.
8. Replace a `.commit` left by another session;
   update your own message as the diff changes.
