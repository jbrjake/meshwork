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

## comments
- 2026-11-13T22:21Z [claude (45f7aa02-18ab-49eb-8c25-6305d5317ae6)] Owner, in the session transcript of 2026-11-13, asked whether `reopen` should take a dropped task so that `drop` can name it as the way back:
  
    "yes let reopen take dropped, we've had incidents where tasks were improperly dropped and i had to ask the agent to restore them."
  
  So this task now includes: `reopen` takes dropped → open, the file comes back out of the archive as it does for a done task, and the claim and handoff rules of a reopen apply. Today `reopen`'s allowed-from is blocked, doing, done (src/cli/transition.rs), and tests/suite/e2e_lifecycle.rs asserts that `reopen` on a dropped task fails, under the comment "dropped is terminal for reopen (DESIGN §6: blocked|doing|done)". That assertion, DESIGN §6's reopen row and the skill's status line move in the same commit. Nothing is built yet.
