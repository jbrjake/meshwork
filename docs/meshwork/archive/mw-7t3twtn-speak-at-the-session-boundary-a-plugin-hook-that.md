---
id: mw-7t3twtn
title: "Speak at the session boundary — a plugin hook that, past a context line, tells the agent at close to hand off and at start not to take another task"
category: plugin/hook
seq: 160
verify: run cargo test e2e::plugin_hook_session_boundary
docs: [docs/CASE-STUDY-sessions-on-0.5.md#64-the-session-boundary-plugin-hook, docs/CASE-STUDY-sessions-on-0.5.md#31-stop--the-session-boundary-is-typed-by-hand]
status: done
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
- 2026-12-02T21:14Z handoff by claude (502a8e67-ffdf-4aa0-98cf-5875cf77a1eb)
- 2026-12-02T21:14Z handoff by claude (502a8e67-ffdf-4aa0-98cf-5875cf77a1eb)
- 2026-12-02T21:49Z open→doing — claimed by claude (dc0fa9eb-610a-4519-b301-0007913eee60)
- 2026-12-02T22:06Z doing→done — verify exit 0 @ d77cb27+12

## comments
- 2026-12-02T19:36Z [claude (f70c67bd-7b2f-4265-99f1-db2cd1895399)] owner, asked "At what context size should the hook tell the agent to hand off, and is that one number for every repo or set per repo? The 0.5 case study found the first wrap-up prompt at 377K tokens (p25), 459K (median) and 565K (p75).": "750k"
- 2026-12-02T22:06Z [claude (dc0fa9eb-610a-4519-b301-0007913eee60)] Built as `hooks/session-boundary.sh`, registered in `.claude-plugin/plugin.json` under `PostToolUse` (arg `close`) and `PreToolUse` (arg `start`). What the build settled, and what was decided on the owner's behalf and is his to reverse.
  
  From the raw pages (`code.claude.com/docs/en/hooks.md`, `permissions.md`), read before designing:
  - A handler can be filtered to one command: `"if": "Bash(*meshwork close *)"` (permission-rule syntax, a `*` anywhere, each subcommand of a compound command checked). The filter is best-effort, so the script still reads the command itself; without the filter the script would be spawned after every Bash call.
  - `PostToolUse` fires only when the Bash call exits 0. A `close` whose verify fails exits non-zero and goes to `PostToolUseFailure`, so the hook speaks at closes that closed, unless the command masks the exit (`close x; echo $?`).
  - A `deny` is final for that call. "Override by saying why" is therefore a second call: the hook refuses a `start` once per session and task and lets the same start through when it is run again. It cannot hear a reason; the refusal asks the agent to say why and repeat.
  
  From real transcripts, checked before trusting the handoff's notes:
  - The session's context is the last record that has `"usage":{"input_tokens":`, is `"type":"assistant"` and is not `"isSidechain":true`. The type check is needed: a foreground subagent's result is a main-thread `user` record whose `toolUseResult.usage` has the same shape and counts the subagent's context (seen in an archived session; 1 of 400 sampled files). Background subagents leave `"usage":{"totalTokens":…}` attachments, which the needle already skips.
  - Scanning a whole 6.1 MB transcript takes 37 ms, so the script reads the whole file: no tail window to get wrong. It only reads it once the command has matched.
  - macOS `grep` refuses an interval above 255 (`.\{0,600\}`), which the Claude shell's own `grep` accepts; the window is cut with `cut -b1-600` instead.
  
  Run in the real harness, twice, with `claude -p --plugin-dir <scratch copy, line lowered to 1000>` on Claude Code 2.1.332 (hooks do run headless):
  - In a scratch store: the hook input is one compact line; after `close` the agent received `PostToolUse:Bash hook additional context: meshwork: context is 28K tokens; …`; the first `start` came back as the tool error `PreToolUse:Bash hook error: meshwork: … To start pr-tt424hh anyway, say why and run the same start again.`; the identical start then ran. The agent's own account: it would follow the sentence in a normal session.
  - From a directory with no store, working the scratch store by `cd`: the sentence arrived at both verbs, the `start` was not refused, nothing was written there, and an unrelated `git log` call ran neither handler.
  - The hook's `session_id` is the id inside the shim's session author (`claude (<session_id>)`), on both runs. The checklist task can match `claimed-by:` on it.
  
  Decided here, the owner's to reverse:
  - The sentence is the task body's, with the store's name in front: `meshwork: context is 760K tokens; this store hands off above 750K — write the handoff on the next task and stop; do not start another.` The docs advise statements over commands for added context; the agent in the live run treated it as its own tooling's guidance.
  - Past means above 750,000, not at it. `K` is thousands, rounded down.
  - The hook needs no pin and no store to speak: a command that runs the verb is the evidence. A session whose project has no `docs/meshwork/` (one rooted above its repos) gets the sentence at `start` too and no refusal, because a refusal nothing remembers could never be passed.
  - What was refused is one `<session> <task>` line in `docs/meshwork/.cache/session-boundary` of the session's project, gitignored.
  - Inside a subagent (`agent_id` in the input) the hook is silent.
  - A verb counts only where the shell would run it: start of the command or after `;`, `|`, `&`, `(` or a newline, past leading `VAR=value` words, `meshwork` by any path, then the verb and an id. Wrapped forms (`time …`, `timeout 30 …`), a quoted program path, and a flag before the id are not matched and pass in silence. A heredoc line that begins with the invocation is matched.
  
  Not verified: the script on Linux. It was run under macOS `/bin/sh` and under `dash` with BSD tools; no GNU grep or sed was at hand, and CI runs no tests. It uses `grep -E/-F/-o/-x`, `sed -En`, `cut -b`, `tail`, `head` and POSIX parameter expansion only.
  
  Tests: `e2e::plugin_hook_session_boundary_*`, five. Each of 34 one-line breaks of the script failed at least one of them.
