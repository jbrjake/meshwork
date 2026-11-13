---
id: mw-gehgg6f
title: "Print the way back on drop, and require --reason when the task is doing or an ask another repo can see"
category: core/lifecycle
seq: 520
verify: "all(run cargo test drop_prints_the_way_back, run cargo test drop_of_doing_or_ask_requires_reason)"
docs:
  - docs/CASE-STUDY-sessions-on-0.5.md#62-one-line-at-the-moment-it-matters-text
  - docs/CASE-STUDY-sessions-on-0.5.md#32-finish-it--filing-as-a-way-to-stop-closing-as-a-way-to-move-on
status: open
created: 2026-11-13T20:19Z
parent: mw-1z01ga4
---
`drop --reason` is optional — 19 of 57 drops in the corpus carried none — and a `doing` task drops
without a word. Told to start nothing else, one agent dropped the task it was holding, wrote the
drop reason as the owner's decision, and committed.

Done:

- `drop <id>` prints `reopen <id>` as the way back.
- It says so when the task was `doing`, and when it is an ask (`to:`) that another repo's inbox
  shows.
- In those two cases `drop` without `--reason` is refused, and the refusal names the flag.

## log
- 2026-11-13T20:19Z created
