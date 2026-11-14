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
status: done
created: 2026-11-13T20:19Z
parent: mw-1z01ga4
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
- 2026-11-13T23:52Z open→doing — claimed by claude (397bc047-f9e0-4d83-8722-3f996c553dee)
- 2026-11-14T00:07Z doing→done — verify exit 0 @ 3984d7b+2

## comments
- 2026-11-14T00:07Z [claude (397bc047-f9e0-4d83-8722-3f996c553dee)] What landed, what was chosen, what was measured.
  
  Landed. `prime` prints, directly ahead of `next →`:
  
      started in other sessions, still doing (N) — finish or release these first (reopen <id> releases):
      - <id> [<claimant>, Dd] <title>
  
  and under the local `next →` line, `  last log: <the task's last log line>`. `--json` carries `doing_in_other_sessions` (every row: `id`, `title`, `claimed_by`, `since`, `age_days`) and `next.last_log`. The block is `src/cli/prime_doing.rs`; DESIGN §7b has it as 2c, and the last log line under 3.
  
  Chosen, where the body left room:
  
  - "This session" is `MESHWORK_AUTHOR` alone, as the handoff said — `cli/session.rs`, the identity the tally uses. A human at a terminal has none, so `prime` run by hand lists every claimed `doing` task, the reader's own included. `start`'s "you already hold this" reads the longer chain, down to `default_author`; the block does not, because a standing name cannot tell one sitting from the next and would hide exactly the tasks the block exists for.
  - A `doing` task with no claim is not in the block: the body asks for the tasks another session claimed, and a row needs a claimant. It stays in the weather.
  - The header names the verb that releases — `reopen <id>` — since nothing else in the digest says what "release" is.
  - Rows are oldest claim first, and the claimant and age sit ahead of the title so the 160-byte clamp can only cost title.
  - The cap is five rows, then `… and N more — q "SELECT id, claimed_by, title FROM tasks WHERE status = 'doing'"` — a line with something to run. Under the budget the block drops to three rows before anything else is cut: the weather already lists every `doing` task, so those rows are the one thing the digest can give up and still have on the page. That puts a step ahead of the inbox collapse in `cli/pulse.rs` `fit`, which now takes the starting `Cuts`.
  - The last log line is the last one as written, `created` and `handoff by …` included. Under a handoff it repeats who and when beside the `[handoff by …, Nd]` tag; it was left literal so the line is always there to read.
  - The weather's `- doing …` lines are untouched, so a task left by another session is on the page twice: described in the weather, and as an instruction ahead of `next →`.
  
  Measured, on the green gate at 3984d7b. §8 has this store's `prime` at 5,034 bytes of 6,144 — the gate runs with no session author, so that is with this task in `doing` and the block listing it. §7 has `prime_1k` at 40 ms against 100. §9 replays the README clean: 18 fences, 45 commands. Both e2e tests were watched red before the code; the budget half of the capped test and `cli::pulse::tests::fit_gives_up_the_least_first` were watched red against a floor of 5.
  
  For the owner:
  
  1. The README's two `prime` transcripts now omit one real line each — `  last log: …` under `next →`. His to add or leave.
  2. The block says "finish or release these first" over every claim, a parallel session's claim of today included; the skill says to respect others' claims. The age on the row is the only thing that tells the two apart. Whether a same-day claim should be worded differently, or left out, is his call.
