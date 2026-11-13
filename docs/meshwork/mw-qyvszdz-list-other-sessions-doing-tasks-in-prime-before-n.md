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
