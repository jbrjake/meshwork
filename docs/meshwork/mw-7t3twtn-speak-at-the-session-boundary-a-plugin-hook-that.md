---
id: mw-7t3twtn
title: "Speak at the session boundary — a plugin hook that, past a context line, tells the agent at close to hand off and at start not to take another task"
category: plugin/hook
seq: 160
verify: run cargo test e2e::plugin_hook_session_boundary
docs: [docs/CASE-STUDY-sessions-on-0.5.md#64-the-session-boundary-plugin-hook, docs/CASE-STUDY-sessions-on-0.5.md#31-stop--the-session-boundary-is-typed-by-hand]
status: open
created: 2026-12-02T15:39Z
blocked-reason:
parent: mw-pgdgnfm
---
Ruled in. The owner, 2026-12-02, in session: "19 and 20 also seem like good ideas." This is the
case study's item 19. The item named a ruling of its own: whether a hook that speaks mid-session
sits inside the "no notifications" fence. The owner took the item as written, so the hook speaks.

Why: 186 of 481 opener sessions (39%) got a typed wrap-up prompt, and the trigger was context, not
task count. Context at the first such prompt was 377K tokens at p25, 459K median and 565K at p75.
61 openers already carried a "pause at natural breaking points" clause, and 28% of those sessions
still needed the prompt. The agent has the rule and no signal that the moment has come (§3.1).

The shape, from §6.4:

- A `PostToolUse` hook on Bash. After a `meshwork close` (the command is in the hook input), it
  reads the current context size from the last usage record in `transcript_path`. Past the line,
  it returns `additionalContext`: "context is 470K; this store hands off above <N> — write the
  handoff on the next task and stop; do not start another."
- A `PreToolUse` hook on a `meshwork start` past the line returns `permissionDecision: "deny"` with
  the same sentence as the reason, which the agent can override by saying why.
- Registered in `.claude-plugin/plugin.json` beside the SessionStart hook.

The hooks reference was read in raw for the case study. The facts it rests on: `additionalContext`
is added to Claude's context beside the tool result; the input carries `transcript_path` and, for
Bash, `command`; no field gives the current context size, and the transcript "is written
asynchronously and may lag". Re-read the page before building, because the case study's design
came from documentation only and was never run.

The line is 750K tokens of context, one number for every repo. The owner, 2026-12-02, asked
"What line, as one number for every repo?", answered "750k".

## log
- 2026-12-02T15:39Z created
- 2026-12-02T15:39Z open→blocked — a question for the owner: At what context size should the hook tell the agent to hand off, and is that one number for every repo or set per repo? The 0.5 case study found the first wrap-up prompt at 377K tokens (p25), 459K (median) and 565K (p75).
- 2026-12-02T19:36Z blocked→open — owner answered

## comments
- 2026-12-02T19:36Z [claude (f70c67bd-7b2f-4265-99f1-db2cd1895399)] owner, asked "At what context size should the hook tell the agent to hand off, and is that one number for every repo or set per repo? The 0.5 case study found the first wrap-up prompt at 377K tokens (p25), 459K (median) and 565K (p75).": "750k"
