---
id: mw-gehgg6f
title: "Print the way back on drop, and require --reason when the task is doing or an ask another repo can see"
category: core/lifecycle
seq: 520
verify: "all(run cargo test drop_prints_the_way_back, run cargo test drop_of_doing_or_ask_requires_reason)"
docs:
  - docs/CASE-STUDY-sessions-on-0.5.md#62-one-line-at-the-moment-it-matters-text
  - docs/CASE-STUDY-sessions-on-0.5.md#32-finish-it--filing-as-a-way-to-stop-closing-as-a-way-to-move-on
status: done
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
- 2026-11-13T23:11Z open→doing — claimed by claude (a0211ecd-998d-44d0-907b-363b26543281)
- 2026-11-13T23:19Z doing→done — verify exit 0 @ 013142f+2

## comments
- 2026-11-13T22:21Z [claude (45f7aa02-18ab-49eb-8c25-6305d5317ae6)] Owner, in the session transcript of 2026-11-13, asked whether `reopen` should take a dropped task so that `drop` can name it as the way back:
  
    "yes let reopen take dropped, we've had incidents where tasks were improperly dropped and i had to ask the agent to restore them."
  
  So this task now includes: `reopen` takes dropped → open, the file comes back out of the archive as it does for a done task, and the claim and handoff rules of a reopen apply. Today `reopen`'s allowed-from is blocked, doing, done (src/cli/transition.rs), and tests/suite/e2e_lifecycle.rs asserts that `reopen` on a dropped task fails, under the comment "dropped is terminal for reopen (DESIGN §6: blocked|doing|done)". That assertion, DESIGN §6's reopen row and the skill's status line move in the same commit. Nothing is built yet.
- 2026-11-13T23:19Z [claude (a0211ecd-998d-44d0-907b-363b26543281)] What landed.
  
  `drop` prints, under its transition line, what the task was when that matters and always the way back:
  
      wo-abc doing→dropped
      it was doing — claimed by maya
      it was an ask to governor — withdrawn from that repo's inbox
      way back: `reopen wo-abc`
  
  An open task that is no ask prints the transition line and the way back. `--json` gains `ask_to`, the repo or null; `from` already says whether it was doing.
  
  `drop` without `--reason` is refused for a task that is `doing` or carries `to:`, before anything is written and before the registry scan:
  
      cannot drop wo-abc without --reason: it is doing and it is an ask to governor — drop wo-abc --reason "<why it stops>"
  
  One fact or both, joined. The demand is made only of a task `drop` would take: a done task still gets the status refusal and no word about `--reason`. A bare drop of an open or blocked task that is no ask stays legal, as the 2026-08-22 ruling left it.
  
  `reopen` takes a dropped task: dropped → open, the file back out of the archive, the drop and its reason still in the log, no claim carried over. The owner's words for this are on this task in the comment above; I checked them against the raw transcript of that session before building on them — the sentence is in a `user` record of 2026-11-13T22:18:51, typed, not an agent's summary.
  
  Where: `src/cli/dropped.rs` (`Dropped`: what the task was, the demand, the lines), called from `drop` and from the shared `transition` in `src/cli/transition.rs`. `transition` crossed clippy's 100-line limit by one with this, so the file-rewrite half moved into `rewritten` — the same statements in the same order, behind the tests that already pin them.
  
  Tests, both seen red first: `e2e::drop_prints_the_way_back` (the three shapes of the output whole, the JSON key, and the round trip through `reopen`), `e2e::drop_of_doing_or_ask_requires_reason` (doing; an ask, open and blocked; both at once; nothing written on refusal; with the reason each goes; the bare drops that stay legal; the done task). Two existing tests moved with the rule: `claim_released_on_close_drop_reopen_kept_on_block` dropped a task in hand with no reason and now gives one; the lifecycle test asserted that `reopen` refuses a dropped task and no longer does.
  
  Docs: DESIGN §6's row says all of it. The `--help` lines for `drop`, `--reason` and `reopen` say it. The skill gains five words — "`reopen` undoes a drop" — and its body is at 8,190 of 8,192 bytes.
  
  That budget is the constraint on what is left under the umbrella: each of the six children that add a flag has to be taught in SKILL.md in the same commit, and there are two bytes. Room has to come from moving prose to `references/`, or from mw-6xvnv53 if the owner lets the checklist bullet go (about 330 bytes).
  
  The README shows neither `drop` nor `reopen` in a transcript; its replay is unchanged.
