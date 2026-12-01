# AI Practice

Working with an agent goes better when you set the stage.
Agents load [AGENTS.md](../../../AGENTS.md) and the guides they need,
so your job is to scope the work, supply context, and judge the result.
Treat the agent as a fast collaborator, not an oracle:
good delegation and careful review matter more than long prompts.

## Delegating Work

1. Give one scoped task per session with a clear goal and acceptance criteria.
2. Share context the agent cannot infer: links, failing output, prior decisions.
3. Name the files or packages likely involved to save search time.
4. Ask for a plan before risky or multi-file work, then approve or redirect.
5. Let the agent ask questions; a precise answer is cheaper than a guess.
6. Prefer a subtask for a narrow follow-up, then resume the main task.

A narrow follow-up fits a subtask because it keeps the main context intact.
[subtask.md](subtask.md) covers when to split the work and how to resume.
Use it for a single detail rather than for a change that needs the whole picture.

## Reviewing Results

1. Read `git diff` before trusting any summary.
2. Require tests or lint when they exist; reject unverified claims.
3. Check that the change matches the request and nothing extra slipped in.
4. Review `.commit` wording, stage files, then run `git commit -F
   .commit` yourself.
5. Keep commits small enough to review in one sitting.

## Recovering Direction

1. Interrupt early when direction drifts; early correction is cheap.
2. Revert with git rather than asking for a counter-edit over a bad change.
3. Start a fresh session when a wrong turn has polluted the context.
4. Record durable decisions in guides or comments so future sessions stay short.

The guides exist so you and the agent do not rediscover rules every session.
When a rule is wrong, fix the guide in a small commit instead of working around it silently.
Short, current guides keep both humans and agents moving quickly.
