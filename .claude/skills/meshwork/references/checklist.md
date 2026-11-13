# The harness checklist

Read this when you `start` a task, or when the session has no checklist tool.

The checklist is what the owner watches while you work: what is in hand, what
comes next, what just landed. meshwork is the record. The checklist is the
display of this session's slice of it.

## Using it

- When you `start` a task, put it on the checklist with the steps you plan,
  before the first step.
- Mark a step in progress when you begin it and done when it lands — as it
  happens, never in one pass at the end.
- A step you discover goes on the checklist when you discover it. Work for a
  later session is a meshwork task, never a checklist row.
- Nothing lives only on the checklist. A decision, a finding or a blocker
  goes in the store: a comment, an edge, a task.

## The tools

Claude Code offers one of two sets, never both:

- `TaskCreate` adds a row and `TaskUpdate` changes its status; `TaskList` and
  `TaskGet` read them back.
- `TodoWrite` manages the same checklist through one tool.

Use whichever the session lists. If it lists neither, the session's model is
one Claude Code leaves these tools out of by default, and nothing reaches the
checklist. Say so to the owner once: starting Claude Code with
`CLAUDE_CODE_ENABLE_TODO_TOOLS=1` in the environment provides them on every
model. Then carry on — the store is the record either way.
