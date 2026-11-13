---
id: mw-b4753q0
title: "Print what close leaves behind — open tasks filed from it, the dependents it just made ready, and for an ask the local work waiting on the answer"
category: core/lifecycle
seq: 430
verify: run cargo test close_prints_what_it_leaves_behind
docs:
  - docs/CASE-STUDY-sessions-on-0.5.md#62-one-line-at-the-moment-it-matters-text
  - docs/CASE-STUDY-sessions-on-0.5.md#32-finish-it--filing-as-a-way-to-stop-closing-as-a-way-to-move-on
status: open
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
