---
id: mw-b4753q0
title: "Print what close leaves behind — open tasks filed from it, the dependents it just made ready, and for an ask the local work waiting on the answer"
category: core/lifecycle
seq: 430
verify: run cargo test close_prints_what_it_leaves_behind
docs:
  - docs/CASE-STUDY-sessions-on-0.5.md#62-one-line-at-the-moment-it-matters-text
  - docs/CASE-STUDY-sessions-on-0.5.md#32-finish-it--filing-as-a-way-to-stop-closing-as-a-way-to-move-on
status: done
created: 2026-11-13T20:19Z
parent: mw-1z01ga4
---
`close` looks only at the verify and prints only the transition. The hottest family in the study
— 26 incidents, 21 at heat 3 — is a task closed with its remainder filed as new tasks, and nothing
at the moment of closing shows that remainder to the agent or to the owner reading over its
shoulder.

Done — after the transition line `close <id>` prints, each part only when it has rows:

- open tasks filed `from:` this one;
- tasks that `needs:` it and what each is now — ready as of this close, with its age ("ready as of
  now — open 12 days"), or still waiting, and on what;
- when the closed task is an ask (`to:`): this repo's open tasks linked to it, the work that has
  yet to adopt the answer.

All of it derives from edges and the log the store already holds; no new state. `--json` carries
the same lists, and the lines are sanitized like every text seam.

## log
- 2026-11-13T20:19Z created
- 2026-11-13T21:22Z open→doing — claimed by claude (45f7aa02-18ab-49eb-8c25-6305d5317ae6)
- 2026-11-13T21:25Z doing→done — verify exit 0 @ 2ec9bc7+3

## comments
- 2026-11-13T21:25Z [claude (45f7aa02-18ab-49eb-8c25-6305d5317ae6)] Landed in 2ec9bc7 (src/cli/close_leaves.rs; both success paths of close call it — verified and waived).
  
  What prints, each part only when it has rows, in queue order (seq, then created):
  - `filed from it, still open (N):` — live tasks whose discovered-from is the closed task; a status other than open rides in brackets.
  - `needed it (N):` — live tasks with a needs edge to it, each with what it is now: `[ready as of now — open 12 days]` when the queue's own predicate holds (open, nothing unmet, no live child, not an ask), `[still waits on a, b]` naming the needs still unmet, or its status. A foreign need the store cannot see counts as unmet, as it does for `ready`.
  - `linked to this ask, yet to take its answer in (N):` — only when the closed task carries `to:`; live local tasks joined to it by `relates` in either direction. Tasks that `needs:` the ask are in the list above.
  `--json` carries the three lists under `leaves`, empty arrays when there is nothing.
  
  Choices:
  - Local store only. A sibling repo's task that needs this one is not listed; `drop` has a registry scan for that case and close does not, and the task said the lists derive from what the store holds.
  - No cap on the lists. A close that leaves thirty tasks filed from it should show thirty; that is the incident this is for.
  - Read after the write through one query session, so the closed task counts as done and "unmet" is the queue's reading. A failed read prints nothing; the close is already on disk.
  
  One thing the test taught me: I had written "closing the other prerequisite prints nothing more" and the binary printed the dependent that still needed it. The test was wrong and the line was right.
  
  Process note: I ran `start` on this task after the code was written, so start's red-check saw a verify already green. The test was observed failing before the implementation (three failures at the three assertions), by running it, not by start.
