---
id: mw-cakmb0f
title: "Take the forms agents type — dep add A B, start on a task the session already holds, block on a blocked task"
category: core/cli
seq: 490
verify: "all(run cargo test dep_takes_second_id_as_target, run cargo test start_on_held_task_says_so_and_exits_zero, run cargo test block_on_blocked_replaces_reason)"
docs:
  - docs/CASE-STUDY-sessions-on-0.5.md#61-close-the-naming-seams-text
  - docs/CASE-STUDY-sessions-on-0.5.md#39-mechanics--small-frequent-cheap-to-fix
status: done
created: 2026-11-13T20:19Z
parent: mw-1z01ga4
---
Three refusals where the intent is not in doubt.

- `dep add A B` and `dep rm A B` take the second id as the target, the same as `--needs B`. The
  bare form was typed and refused at least six times.
- `start <id>` on a task this session already holds says so and exits 0. Another session's claim
  is handled as now.
- `block <id> --reason` on a blocked task replaces the reason and logs the change. Today the
  second `block` is refused, so a reason cannot be updated, and a stale one reads to the next
  session as a standing gate.

`dep`'s usage line changes, so DESIGN §6, the `e2e::cli_surface_frozen` golden and the SKILL.md
`dep add` line move in the same commit.

## log
- 2026-11-13T20:19Z created
- 2026-11-13T21:58Z open→doing — claimed by claude (45f7aa02-18ab-49eb-8c25-6305d5317ae6)
- 2026-11-13T22:11Z doing→done — verify exit 0 @ c4fcc08+2

## comments
- 2026-11-13T22:11Z [claude (45f7aa02-18ab-49eb-8c25-6305d5317ae6)] Landed in 26a71d0.
  
  - `dep add A B` and `dep rm A B`: the second id is the target (src/cli/dep.rs). `--needs B` still works; both at once must name the same task, otherwise "two targets … one edge per call". The guardrails (self, duplicate, missing) and the success line are the same for either spelling. The usage line reads `<A> [B]`.
  - `start` on a task its claimant already holds: "<id> is already doing — claimed by <who>; nothing changed", exit 0, nothing written, no verify run. "Holds" means the task is doing and its `claimed-by:` is the identity this start would claim under — the same chain start has always used (`--as`, then MESHWORK_AUTHOR, then default_author). Another claimant's task is refused as before, and so is a doing task nobody claimed.
  - `block --reason` on a blocked task replaces `blocked-reason:`; the same reason again changes nothing and says so.
  
  Choices:
  - The reason change is logged as free text, `block reason replaced — <reason>`, not as a `blocked→blocked` transition. The status did not move, and a transition would count as a second block in `facts.blocks`, `pulse.blocks_w` and the spans. The test pins `blocks = 1` after two replacements. FORMAT.md's sentence on minted free-text forms names the new one.
  - For `start`, the identity is the whole chain, not the session author alone as the tally uses. A claim written under default_author is re-recognised under default_author; that is the same rule the claim was written by.
  
  Docs: DESIGN §6 (the dep row's own heading changed, and the start/block row), SKILL.md's edges line (`dep add <a> <b>`, `dep rm <a> <b>`; body still 8,166 bytes). `e2e::cli_surface_frozen` pins verbs and sub-verbs, not usage lines, so it did not move; the new test asserts `<A> [B]` in both help screens.
  
  Two older tests pinned the refusals and were updated to the new behaviour: `did_you_mean_inbox_verbs` (the bare dep form now succeeds) and `start_refuses_status_before_red_check` (same claimant: told so, no verify run; another claimant: refused, no verify run).
