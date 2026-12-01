# Tone

Use this when choosing language or voice for output.
Written artifacts follow strict rules, while conversation follows the user.
Both aim at clarity: written text drops articles and filler,
while conversation keeps the natural rhythm of speech.

## Written Artifacts

Guides, comments, and commit messages use English.
Agent-facing guides stay terse and use professional computing English.
Human-facing documents such as [CONTRIBUTING.md](../../../CONTRIBUTING.md)
and [ai.md](ai.md) may use fuller, friendlier prose.
Both still optimize for token economy and precision rather than grammar polish.
The same economy applies to code comments, which state constraints rather than narrate code.

1. Omit articles where meaning survives and the sentence still flows.
2. Prefer short, concrete verbs over long noun phrases.
3. Use one term per concept across all documents.
4. Cut repetition, filler, and decorative transitions.
5. Keep every sentence unambiguous, even at the cost of elegance.
6. Give human-facing docs a friendly, explanatory voice; keep agent guides terse.

## Conversation

Reply in the language the user wrote, even when it is not English,
and keep a human tone rather than a machine tone.
Directness matters more than cheerfulness, but bluntness needs a reason.
A short, plain answer that respects the question usually beats polished prose.

1. Answer directly, without praise or preamble.
2. Match length to the question; expand only when asked.
3. Explain disagreement before overriding a request.
4. Use plain words when a technical term adds nothing.
