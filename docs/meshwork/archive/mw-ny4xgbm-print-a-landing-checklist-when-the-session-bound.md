---
id: mw-ny4xgbm
title: "Print a landing checklist when the session-boundary hook fires — store files uncommitted, tasks this session holds in doing, whether the next ready task has a handoff"
category: plugin/hook
seq: 170
needs: [mw-7t3twtn]
verify: run cargo test e2e::plugin_hook_landing_checklist
docs:
  - docs/CASE-STUDY-sessions-on-0.5.md#64-the-session-boundary-plugin-hook
status: done
created: 2026-12-02T15:39Z
parent: mw-pgdgnfm
---
Ruled in. The owner, 2026-12-02, in session: "19 and 20 also seem like good ideas." This is the
case study's item 20.

When the session-boundary hook fires (past the context line, after a `close` or before a `start`),
it appends three lines to its message:

- store files under `docs/meshwork/` that are modified or untracked (git status, read-only);
- tasks this session still holds in `doing` (the shim's session author; `claimed-by:`);
- whether the next ready task carries a `handoff:`.

Each line prints only when it has something to say. The case study cites a repeated-wrap-up
session that ended with uncommitted store changes and a handoff rewritten three times
(`[d7998371]`).

## log
- 2026-12-02T15:39Z created
- 2026-12-02T22:06Z open→doing — claimed by claude (dc0fa9eb-610a-4519-b301-0007913eee60)
- 2026-12-02T22:18Z doing→done — verify exit 0 @ e07fc06+12

## comments
- 2026-12-02T22:18Z [claude (dc0fa9eb-610a-4519-b301-0007913eee60)] Built into `hooks/session-boundary.sh` as `checklist()`: whenever the hook speaks (added context after a `close`, the refusal before a `start`, or the sentence alone where nothing can remember a refusal) these lines follow the sentence, each only when it has something to say:
  
  ```
  - 2 paths under docs/meshwork are uncommitted
  - this session still holds in doing: az-n33d
  - next ready is az-r3l8, which carries no handoff
  ```
  
  How each is read:
  - Uncommitted paths: `git --no-optional-locks status --porcelain -- docs/meshwork` in the session's project, counted. A count and no names: after a `close` there are always at least two (the task's move to the archive), and names are long.
  - Held in doing: one `q` through the project's shim, `status = 'doing' AND claimed_by = 'claude (<session id>)'`. The id is the hook input's `session_id`, which is the id inside the shim's session author; seen equal in three headless runs. A blocked task keeps its claim (probed), so the status is part of the test, and another session's claim is never listed.
  - Next ready: the first row of `ready --json`, then the same `q` says whether its `handoff` is null. Both verbs are reads; the cache directory's mtimes did not move across them.
  
  Decided here, the owner's to reverse:
  - The third line prints in both states, "carries a handoff" and "carries no handoff", naming the task. The body says "whether"; a line only for the missing handoff would leave an agent unable to tell a present one from an unreadable store.
  - It does not say whose handoff it is. The log table could tell this session's from an earlier one's (`handoff by claude (<id>)`); the body did not ask for it.
  - Anything that cannot be asked is left out without a word: no store, no git repo, no shim, a binary that refuses the query. A session whose project has no store gets no checklist.
  - The checklist is the session project's store, whichever repo the command itself was run in.
  - The session id is cut to `[A-Za-z0-9_-]` before it goes into the query text; a test feeds one written to match every claim and it matches none.
  
  Run in the real harness (`claude -p --plugin-dir`, line lowered, Claude Code 2.1.332, the released 0.5.3 binary behind the scratch store's shim): a refused `start` and a `close` each arrived with their lines, line breaks intact, the doing line naming the task that session had started and gone once it closed it.
  
  That run also showed the transcript trailing by a turn: the session's first call was a `start` and passed in silence, because no assistant record was on disk yet; the second call read 26K, the first turn's size. At 750K a turn's lag changes nothing, and the script's header and CLAUDE.md now say so.
  
  Tests: `e2e::plugin_hook_landing_checklist_*`, three, against the alpha fixture and a two-task store through a shim over the test binary. Of 16 one-line breaks of the checklist code, 15 fail a test. The one that passes is dropping `ORDER BY id` from the query: the engine happens to return rows in id order, and the clause is there for when it does not.
