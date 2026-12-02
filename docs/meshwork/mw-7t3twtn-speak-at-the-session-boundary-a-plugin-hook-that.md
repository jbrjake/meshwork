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
handoff: |
  Where mw-pgdgnfm stands after the session of 2026-12-02 (502a8e67):
  eight of fourteen children are closed, each on a green gate: the force
  push out of the notes replay, the five bug fixes, the docs alignment and
  cross-repo show (`tree mw-pgdgnfm` lists them). Left, in seq order: this
  task (160), mw-ny4xgbm (170, the checklist, waits on this), then the
  notes demo's three: the license at the start of every replay (172), the
  held task (174), the once-over (178). Nothing was pushed in any repo.
  
  The README task (seq 135, `blocked` lists it) is held on the owner and
  is not yours to move. README.md is modified in the tree and uncommitted
  on his word: "i'll review the readme changes when i'm ready, leave them
  uncommitted". Do not commit it, do not discard it, and commit with
  pathspecs so it never rides along. When he has committed it: reopen,
  close.
  
  Also uncommitted and not this lane's:
  docs/SPIKE-prioritization-rubric.md and scripts/rubric/, the rubric
  spike. The bands lane is still held on the two owner questions prime
  leads with; they were put to him at the end of this session and not
  answered in it.
  
  For this task. Nothing is built. What is known:
  - Read the hooks reference raw before designing (`curl -sL
  https://code.claude.com/docs/en/hooks.md`): what PostToolUse and
  PreToolUse receive on stdin, how `additionalContext` and
  `permissionDecision` are returned, and whether a hook entry can be
  filtered to one command. The case study's shape came from that page and
  was never run.
  - The context size has to come from the transcript. A real record, from
  this session's own file: each assistant line carries
  `"isSidechain":false` near its start and
  `"usage":{"input_tokens":2,"cache_creation_input_tokens":2878,"cache_read_input_tokens":497131,"output_tokens":3075,…`
  with the same keys repeated inside a nested `"iterations":[{…}]`, so
  take the first match of each key after `"usage":{`, never a brace span.
  Context is input + cache_creation + cache_read. Text quoted inside a
  tool call or result is stored with escaped quotes, so an unescaped
  `"usage":{"input_tokens":` matches real records only. Skip lines with
  `"isSidechain":true`. The file was 5.8 MB at 497K tokens: read the tail,
  not the whole.
  - The hook is POSIX sh with no jq, like hooks/session-start.sh. Match
  `meshwork close` and `meshwork start` inside the `"command"` string
  only, with the string-bounded regex `primes_itself` now uses; the
  PostToolUse input also carries the command's output, which can quote
  either verb.
  - Open design point, not settled by the task body: how the agent
  "overrides by saying why" once PreToolUse has denied a `start`. A deny
  is final for that call. Candidates: deny the first `start` past the line
  and let a repeat of the same id through, with the state in
  docs/meshwork/.cache/; or return "ask" so the owner decides. Put it to
  the owner if the docs do not settle it.
  - Tests go in tests/suite/e2e_plugin_hook.rs beside
  `plugin_hook_primes_despite_allow_rule` (helpers `run_hook`,
  `adopter_as_left`, `stage_release` are in e2e_plugin_upgrade.rs;
  `run_hook` passes empty stdin today, so it grows a stdin argument and a
  fake transcript). Register the new hook commands in
  .claude-plugin/plugin.json; `arch::manifest_hook_paths_ship` holds every
  command to a tracked executable, and CLAUDE.md names what the plugin
  ships.
  
  Rules this session paid for:
  - The gate's perf section fails when another session loads the machine
  (every median 3 to 6 times baseline at once). Do not wait for a quiet
  machine: re-run. Three of four runs passed at load 12 to 35. Run one
  gate per task and close on it; five fixes piled up behind one failed run
  and the owner asked why nothing was closing.
  - `git commit -F <file>` with the message written by the Write tool;
  commit with explicit pathspecs.
  - A store comment that reports an owner ruling from another session can
  be checked: sessions he runs from the portfolio root keep their
  transcripts in
  ~/.claude/projects/-Users-jonr-Documents-code-portfolio/<session-id>.jsonl.
  Reading 31f8785e there showed the README ruling ran one sentence past
  what the comment quoted.
  - The README replay has no dump mode. To see every line a fence's
  commands really print, import scripts/check_readme_transcripts.py and
  print proc.stdout per segment; draft the README in scratch, replay the
  draft, then edit README.md to match byte for byte.
  - For the demo tasks: `story/replay.sh --record` can be proved without
  GitHub by pointing every https://github.com/jbrjake/ URL at scratch bare
  remotes with `url.<dir>.insteadOf`; the script is attached to the
  license task (seq 172) as record-probe.sh. The public app and library
  are past day 0, so `--record` refuses them, and there is no reset. The
  owner, in session 31f8785e: "DON'T WORRY ABOUT THE RE-RECORD IT'S NOT
  YOUR CONCERN." Never propose a force push.
  - Carried: clippy holds every function to 100 lines, tests included; e2e
  part-files are `include!`d into one module, so helper names are global
  and take the file's topic as a prefix; watch each new test fail on a
  deliberate break; edit no source while the gate runs; prime sits within
  a few hundred bytes of its 6,144-byte budget, so check `prime | wc -c`
  after store edits.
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

## comments
- 2026-12-02T19:36Z [claude (f70c67bd-7b2f-4265-99f1-db2cd1895399)] owner, asked "At what context size should the hook tell the agent to hand off, and is that one number for every repo or set per repo? The 0.5 case study found the first wrap-up prompt at 377K tokens (p25), 459K (median) and 565K (p75).": "750k"
