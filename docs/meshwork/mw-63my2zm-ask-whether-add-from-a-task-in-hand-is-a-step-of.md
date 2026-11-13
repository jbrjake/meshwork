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
status: open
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
