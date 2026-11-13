---
id: mw-qhrqfyy
title: "Scope lint to what was asked — lint --fix <id> repairs one task, and lint can report only the tasks this session touched"
category: core/hygiene
seq: 560
verify: "all(run cargo test lint_fix_scoped_to_one_id, run cargo test lint_scoped_to_session_touched)"
docs:
  - docs/CASE-STUDY-sessions-on-0.5.md#65-things-sql-showed-are-missing-verb--view
  - docs/CASE-STUDY-sessions-on-0.5.md#39-mechanics--small-frequent-cheap-to-fix
status: open
created: 2026-11-13T20:19Z
parent: mw-1z01ga4
---
`lint --fix`, run to repair one file, bundled the archive and rewrote fifteen unrelated tasks.
And `lint`'s tail in a long-lived store is hundreds of standing warnings, so the one row a session
caused is easy to miss.

The owner asked for this task on 2026-11-13 — "also add tasks for the items in section 6.5 and
6.6". The positional and the flag are new surface on a frozen CLI.

Done:

- `lint --fix <id>` applies only the repairs that touch that task's file, and reports what it left
  unrepaired elsewhere. Bare `lint --fix` behaves as now.
- `lint --session` reports only the tasks the session author touched; its summary line still
  counts the whole store. DESIGN §6 fixes the flag's name.
- DESIGN §6, the `e2e::cli_surface_frozen` golden and the SKILL.md `lint` line land in the same
  commit.

## log
- 2026-11-13T20:19Z created
