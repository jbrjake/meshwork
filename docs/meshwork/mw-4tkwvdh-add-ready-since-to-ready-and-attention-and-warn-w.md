---
id: mw-4tkwvdh
title: "Add ready-since to ready and attention, and warn when a task has sat ready past the decay age while later work was taken"
category: capability/rank
seq: 570
relates: [mw-jzga8yj, mw-b4753q0]
verify: "all(run cargo test ready_since_column, run cargo test lint_ready_stale)"
docs:
  - docs/CASE-STUDY-sessions-on-0.5.md#65-things-sql-showed-are-missing-verb--view
  - docs/CASE-STUDY-sessions-on-0.5.md#5-sql-in-the-wild
status: open
created: 2026-11-13T20:19Z
parent: mw-1z01ga4
---
A fix task that had been unblocked for days sat at a middling `seq` while the stall it would have
fixed cost a session; `why` settled it after the fact — "nothing blocking — every hard dep is
done/dropped". The query that answers "what became ready, and when" was written from scratch more
than once, and run once it listed twelve tasks unblocked and untouched for weeks. Its text is in
the case study's §5.

The owner asked for this task on 2026-11-13 — "also add tasks for the items in section 6.5 and
6.6".

Done:

- `ready` and the `attention` view carry `ready_since`: the date the last `needs:` target went
  terminal, or `created` for a task that never had one. `ready` prints it as an age.
- A lint code warns on a task ready longer than `[decay] triage_days` while tasks that became
  ready after it have been started. That key is the one mw-jzga8yj reads: whichever task lands
  first adds it, and neither adds a second knob.
- FORMAT.md §Views, `FORMAT-views.sql`, `q --help` and the conformance corpus carry the column in
  the same commit.

`close` printing what it just made ready is the same fact at the other end.

## log
- 2026-11-13T20:19Z created
