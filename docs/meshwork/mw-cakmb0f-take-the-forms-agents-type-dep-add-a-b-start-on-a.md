---
id: mw-cakmb0f
title: "Take the forms agents type — dep add A B, start on a task the session already holds, block on a blocked task"
category: core/cli
seq: 490
verify: "all(run cargo test dep_takes_second_id_as_target, run cargo test start_on_held_task_says_so_and_exits_zero, run cargo test block_on_blocked_replaces_reason)"
docs:
  - docs/CASE-STUDY-sessions-on-0.5.md#61-close-the-naming-seams-text
  - docs/CASE-STUDY-sessions-on-0.5.md#39-mechanics--small-frequent-cheap-to-fix
status: open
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
