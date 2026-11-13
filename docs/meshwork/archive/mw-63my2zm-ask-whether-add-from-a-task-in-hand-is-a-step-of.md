---
id: mw-63my2zm
title: "Ask whether add --from a task in hand is a step of it, and print the session's filed-and-closed tally on add and close"
category: core/lifecycle
seq: 440
relates: [mw-b4753q0]
verify: "all(run cargo test add_from_task_in_hand_asks_if_it_is_a_step, run cargo test session_tally_on_add_and_close)"
docs:
  - docs/CASE-STUDY-sessions-on-0.5.md#62-one-line-at-the-moment-it-matters-text
  - docs/CASE-STUDY-sessions-on-0.5.md#32-finish-it--filing-as-a-way-to-stop-closing-as-a-way-to-move-on
status: done
created: 2026-11-13T20:19Z
parent: mw-1z01ga4
---
`add` is frictionless: `add --from <a doing task>` prints only the new id. Four sessions filed a
`doing` task's own last steps as new tasks and then closed or handed off the parent. In the opener
cohort 160 of 481 sessions filed more tasks than they closed, and the owner cannot see the tree
growing: "i feel like you've now spent like 3 sessions in a row on the same work, and just keep
adding more tasks".

Done:

- `add --from <id>`, where `<id>` is `doing` or was closed by this session, prints one more line:
  is this a step of `<id>`? Finish it there, or keep the new task if it is separate work. It
  informs; it never refuses.
- `add` and `close` end with the session's tally — `this session: 4 filed, 2 closed` — counted for
  the session author the shim supplies. `add --batch` prints it once. With no session author the
  line is absent.

The case study reads the tally as already countable from the session author. If a `created` log
line carries no author, recording one is part of this task and a FORMAT.md line.

## log
- 2026-11-13T20:19Z created
- 2026-11-13T21:25Z open→doing — claimed by claude (45f7aa02-18ab-49eb-8c25-6305d5317ae6)
- 2026-11-13T21:53Z doing→done — verify exit 0 @ f8c333c+3

## comments
- 2026-11-13T21:53Z [claude (45f7aa02-18ab-49eb-8c25-6305d5317ae6)] Landed in 9916525, reworked in f8c333c (src/cli/session.rs; add, add --batch and close call it).
  
  The question: `add --from <id>` prints one more line when `<id>` is doing, or is done and was closed by this session — "is this a step of it? Finish it there, or keep the new task if it is separate work." (past tense, and "Reopen it and finish there", for the closed case). It never refuses. A batch asks once per such task with how many it filed from it. `--json`: `from_in_hand`.
  
  The tally: `this session: 4 filed, 2 closed` ends `add` (once for a batch) and a close that happens. `--json`: `session`, null with no author. Counted in tasks, never transitions: a task closed twice by one session is one, and a task reopened since is none.
  
  Where the counts come from changed between the two commits, and the owner may want it the other way.
  - The case study read the tally as already countable from the session author. It was not: neither the `created` line nor a `→done` note says who. The task allowed for that ("recording one is part of this task and a FORMAT.md line"), so the first commit minted `created by <author>` and ` — closed by <author>` under a session author and added both forms to FORMAT.md.
  - The gate then failed at §9. The README's quick start cats a task file, its replay runs with MESHWORK_AUTHOR=claude, and both lines no longer matched what is pasted there. The README is the owner's to edit, so that design could not go green without him.
  - What shipped: the task file is untouched. Each act is one `author TAB filed|closed TAB id` line in `docs/meshwork/.cache/session-ledger`, per-clone and gitignored, where the verify approvals already live. FORMAT.md's sentence on minted forms is back to what it was.
  
  What each way buys:
  - The ledger: no format change, no README change, no session id written into every task forever. The count is per clone and dies with the cache, which is what a session's tally is.
  - The in-file record: who filed and who closed would be queryable from the store, by any reader, for good. FORMAT.md §Views says half of closed work in the field was never claimed, so `sessions` and `attention` under-count; `closed by` would close that gap. It costs two README lines and a FORMAT.md sentence, both his. The diff is small and 9916525 holds it.
  
  "Session author" is `MESHWORK_AUTHOR` only — what the shim sets per agent session. The store's `default_author` is a standing name ("Jon Rubin" here); a tally for it would count everything that name ever did.
  
  The README does not show the tally: its replay tolerates lines a transcript omits, so `this session: …` after add and close is real output the README leaves out. Listed for the owner with the other omissions; not edited.
  
  The e2e helper now removes MESHWORK_AUTHOR from every test command unless the test sets it, since add and close print more when it is set.
