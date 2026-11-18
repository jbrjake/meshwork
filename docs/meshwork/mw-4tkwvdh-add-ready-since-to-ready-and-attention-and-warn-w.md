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
handoff: |
  Nothing is written for this one yet: no test, no code. What follows is
  read from the code, not built.
  
  Three places carry `ready_since`, and they cannot share an
  implementation.
  
  1. The `attention` view. Its body is `V["attention"]` in
  `scripts/mine_views.py`; `FORMAT-views.sql` is that script's `--sql`
  output and is never edited by hand (`mine_views.py --check` holds the
  two equal). The view has one row per live task, so the column is NULL
  for a task that is not ready. `graph.ready` is the predicate. A helper
  view with a short prefix is implementation; FORMAT.md §Views names the
  column and its derivation, and `fixtures/conformance/expected.json` is
  re-blessed with `MESHWORK_BLESS=1 cargo test --test suite --
  format::conformance_corpus`, then read.
  2. `ready`. Its session never registers the views (`src/views.rs`, the
  module doc: the gated `ready` and `prime` sessions must not pay for
  fifty view bodies), and gate §7 holds it under 100 ms at 1K tasks. So
  the age it prints is computed in Rust from the parsed store, the way
  `src/facts.rs` twins `facts`, with a differential test holding the twin
  equal to the view.
  3. The lint code. `src/lint_views.rs::query` registers views and asks
  each
  finding one query; this one adds `attention` to the list it registers.
  
  What "ready since" has to mean for the lint not to lie. The body says
  the
  date the last `needs:` target went terminal, or `created`. Taken alone
  that dates a task released from `blocked` yesterday to the day it was
  filed, and the lint would say it sat ready for weeks. The moment the
  ready predicate last became true is the latest of: `created`, the task's
  own last transition into `open`, the last `needs:` target going
  terminal,
  the last child going terminal. That is my reading, not a ruling.
  
  The README pastes `ready` rows in five transcripts (lines 247, 516, 526,
  534, 561) as bare `id title`, and gate §9 replays them, so the row's
  bytes cannot change for a task filed a moment ago. An age printed only
  from one day up leaves those rows as they are. Run
  `./scripts/check-readme-transcripts.sh` before the gate.
  
  `[decay] triage_days` does not exist yet. `Config` is in `src/store.rs`
  beside `[stats]`; `src/facts.rs` has `TRIAGE_DAYS = 14` and `TRIAGE_H`
  hard-coded, read by the pulse and the inbox. This task adds the key and
  reads it for the new code; mw-jzga8yj moves the pulse onto it.
  
  One thing to measure before the code is named: in this store the parked
  M3 tasks have been ready since August while newer work was started every
  day, so a literal reading warns on each of them at every `lint`. Count
  the rows on this store and on a sibling's before choosing between a row
  per task and a folded line.
  
  Rules the last task paid for:
  - clippy holds every function to 100 lines, test functions too, and the
  suite carries no `allow`. Two long tests became five.
  - `similar_names` fires on `cited` beside `citer`.
  - An assertion on `seq-collision` cannot say which task is the subject:
  the id that sorts first is, and ids are random.
  - Run the gate in the background as `./verify_meshwork.sh > log 2>&1;
  echo "gate exit=$?" >> log`, and edit no source file while it runs.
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
