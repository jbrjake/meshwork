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
status: done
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
- 2026-11-18T15:27Z handoff by claude (1aaed363-3a05-4df7-947d-daab14eeb455)
- 2026-11-18T15:28Z open→doing — claimed by claude (1aaed363-3a05-4df7-947d-daab14eeb455)
- 2026-11-18T15:46Z doing→done — verify exit 0 @ 9fe1567+25

## comments
- 2026-11-18T15:46Z [claude (1aaed363-3a05-4df7-947d-daab14eeb455)] What landed, what was chosen, what was measured.
  
  Landed. `attention.ready_since` — the moment a ready task's ready predicate last became true — in `scripts/mine_views.py` and the `FORMAT-views.sql` it generates, with two helper views (`at_open`, `at_rel`). `ready` prints it as `(ready Nd)` at the end of a row and carries `ready_since` and `ready_days` under `--json`, through a Rust twin, `src/ready_since.rs`, because the gated session registers no views; `graph::ready_since_column_rust_matches_view` holds twin and view equal on five fixture stores. Lint has `ready-stale`, and config.toml has `[decay] triage_days` (default 14), which mw-jzga8yj reads next. REQUIREMENTS has it as MW-S17; FORMAT.md, DESIGN §6 (the `ready` and `lint` rows), TRACE, `references/lint.md` and `references/queries.md` carry it.
  
  Chosen here, none of it put to the owner; each is his to reverse:
  
  1. Ready since is the latest of four moments, where the body named two. The body says the date the last `needs:` target went terminal, or `created`. On that reading a task released from `blocked` yesterday is dated to its filing and the lint says it sat ready for weeks, and an umbrella whose last child closed today is dated the same way. So the column also takes the task's own last return to `open` and its last child going terminal.
  2. `ready` prints the age from one whole day up, and nothing under a day. The README pastes `ready` rows in five transcripts as bare `id  title`, and gate §9 replays them; a task filed a moment ago keeps those bytes. The replay is clean.
  3. "Later work was taken" is counted as tasks filed after the ready moment that were started or closed. A task closed without a `start` counts; a dropped one does not. The count is a floor and the finding says so: work filed earlier and released later was also taken first and is not in it. Counting that too needs each taken task's own ready moment as of its start, which the views do not hold.
  4. An ask is never `ready-stale`: it waits on another repo, not on this queue.
  5. The text report folds the rows into one line, as it does `verify-shell` and `implicit-edge`. Measured on this store: seven of twelve ready tasks carry the finding — mw-7cvse76 (104 days), mw-cvw8 (96), mw-5pcbvxt and mw-nzmzx8k (47), mw-ex5x0y2 and mw-jzga8yj (37), mw-ws8vsr5 (22) — and two of them are work he parked at `seq` 900 and 950. A row each on every run would bury the rest; `lint --explain ready-stale` lists them, `--json` carries every row, and a scoped `lint` folds nothing.
  6. `[decay] triage_days` under 1 reads as the default.
  7. The pulse's `past 14d` and the inbox's triage age still read the constant in `src/facts.rs`. Moving them onto the key is mw-jzga8yj's.
  
  Two tests outside this task changed with the output: `e2e::block_owner_question_leads_prime` asserts a `ready` row four days old, which now ends `(ready 4d)`; `e2e::ready_golden` pins the clock, since its golden now holds a day count.
  
  For the owner: the README's `ready` transcripts are unchanged and say nothing of the age. His to add or leave.
