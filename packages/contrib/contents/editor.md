# Editor

Read this when a task touches editor configuration.
The repository shares VS Code settings only, and agents leave editor preferences to humans.
Both rules keep the workspace predictable across different machines and tools.

## Editor Policy

Only VS Code configuration is shared with the repository.
Local settings for other editors stay ignored,
so they cannot interfere with contributors who use different tools.

1. Commit `.vscode/settings.json` and `.vscode/extensions.json` when they matter to
   shared work.
2. Keep `.idea`, `.vs`, `.zed`, and similar local files ignored.
3. Do not edit `.gitignore` editor entries without an explicit request.
4. Never add configuration for another editor to shared paths.
5. Never revert or delete a human edit to shared settings, even when it looks
   unrelated or auto-added, such as a new spell-check word.

The shared settings pin encoding, line endings, indentation, ruler, formatting,
and spell-check words, so every contributor sees the same editor behavior.
They describe intent for humans, not requirements for agents,
and changing them is a human decision.

## Configuration Ownership

Editor configuration shapes the human experience of the codebase, not program behavior.
Humans tune formatting rulers, spell-check words, and extension recommendations to their workflow.
Agents may read these files for context,
but changes belong to humans unless the user asks for a specific edit.

AI-assisted tools rarely care how the editor looks,
so changing these files on their own adds noise
and can disturb a setup the user tuned carefully.
