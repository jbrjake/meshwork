---
id: mw-qyvszdz
title: "List other sessions' doing tasks in prime before next →, and give next → its last log line"
category: product/prime
seq: 530
relates: [mw-3qvv4ar]
verify: run cargo test prime_lists_other_sessions_doing_before_next
docs:
  - docs/CASE-STUDY-sessions-on-0.5.md#62-one-line-at-the-moment-it-matters-text
  - docs/CASE-STUDY-sessions-on-0.5.md#34-not-that-one--the-queue-against-the-stated-focus
status: open
created: 2026-11-13T20:19Z
parent: mw-1z01ga4
handoff: |
  Nothing is written for this one yet: no test, no code.
  
  Where it goes. `prime` is src/cli/prime.rs `run`; the next block is
  src/cli/prime_render.rs
  `next_block_lines` (it already takes the valid tasks, the ready rows and
  today). The new block
  renders ahead of it. A task's claim is `Task.claimed_by`; this session's
  own identity is
  `cli/session.rs` — `MESHWORK_AUTHOR`, which the shim sets — and a
  task that identity holds stays
  out of the block. With no session author there is no "this session", so
  every claimed `doing`
  task is another's. The age of a claim is the date of the task's last
  `→doing` log line
  (`parse::parse_log_line`), through `clock::days_between`. The last log
  line for `next →` is
  `Task.log.last()`; clamp it with `clamp_bytes(.., LINE_CLAMP)` as the
  lines beside it are.
  
  What it costs. `prime` has 6,144 bytes (prime.rs `BUDGET`) and this
  store's own prime measured
  5,437 at the last gate. The body says the block is capped like
  also-ready: `pulse::fit` is how
  also-ready gives lines back under the budget (prime.rs, around the
  `BUDGET - reserved` lines).
  Gate §8 fails if this repo's prime goes over. prime_render.rs is 571
  lines against a 750
  ceiling; a new block is better in a file of its own.
  
  The README pastes `prime` output. A line it pastes keeps its bytes: the
  `next →` line stays
  exactly as it is and the last log line goes on a line of its own under
  it;
  `./scripts/check-readme-transcripts.sh` is the seconds-long check, and
  what the transcripts
  then omit is reported to the owner, never edited in. `--json` gains keys
  beside the ones it has.
  
  Test name is in the verify; tests/suite/e2e_prime.rs has the helpers,
  and tests set
  `MESHWORK_AUTHOR` per call to play two sessions (e2e_session_tally.rs
  does).
  
  Rules this session paid for, beyond the ones already in CLAUDE.md:
  - A new file under src/ goes in `MODEL_MODULES` in tests/suite/arch.rs
  unless it is under
  src/cli/, or `arch::model_boundary_list_is_complete` fails the gate.
  - Never build a second checkout into this target/ directory: cargo then
  calls its artifacts
  fresh for this tree and the next test run exercises the other checkout's
  code.
  `cargo clean -p meshwork` (and `--release`) undoes it.
  - SKILL.md's body is at 8,190 of 8,192 bytes. This task adds no verb or
  flag, so it needs no
  skill line; the five after it do.
  - The background task's exit code is the wrapper's. Read `gate exit=`
  from the log.
---
`prime` counts `doing` in the weather line and then leads with `next →`. It does not name the
tasks other sessions started and left, so a session that takes `next →` leaves them where they
are.

Done:

- Before `next →`, `prime` lists the tasks in `doing` that another session claimed — id, claimant,
  age of the claim, title — under one line worded as an instruction: finish or release these
  first. None, no block. A task this session holds is not in it.
- `next →` carries the task's last log line, so the reader sees what last happened to the task it
  is being told to take.

Why `next →` leads — its `seq`, who placed it — is the placed-by line of mw-3qvv4ar and is not
built here. The block spends `prime`'s byte budget and is capped like also-ready.

## log
- 2026-11-13T20:19Z created
- 2026-11-13T23:19Z handoff by claude (a0211ecd-998d-44d0-907b-363b26543281)
