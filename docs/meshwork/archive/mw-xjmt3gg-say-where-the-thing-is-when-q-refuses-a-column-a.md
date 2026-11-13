---
id: mw-xjmt3gg
title: "Say where the thing is when q refuses a column — answers, closed, updated, labels, docs, group_concat"
category: core/query
seq: 410
relates: [mw-n33d0yx]
verify: run cargo test q_refusal_names_the_relation_that_has_it
docs:
  - docs/CASE-STUDY-sessions-on-0.5.md#61-close-the-naming-seams-text
  - docs/CASE-STUDY-sessions-on-0.5.md#39-mechanics--small-frequent-cheap-to-fix
status: done
created: 2026-11-13T20:19Z
parent: mw-1z01ga4
---
`q`'s refusal of an unknown column lists the valid fields of the table asked. It does not say
which other relation holds the thing wanted, so the next query is another guess: 24 of the 91
non-trivial questions coded took more than one try, nearly all on a guessed name.

Done — the refusal carries one pointing line for each of these, and the test pins each:

- `answers` on `tasks` (40 refusals): an edge kind; the `asks` view has `answer_gid`.
- `closed`, `updated` on `tasks` (9): `facts.done_at`, `facts.last_activity`.
- `docs`, `labels` on `tasks` (10): not columns of `tasks`; `labels` is a table.
- `group_concat(…)` (9): `string_agg`.

The names the q-names task makes resolve need no hint; this task covers the ones that live in
another relation. The hint names tables, views and columns only, like every user-facing line.

## log
- 2026-11-13T20:19Z created
- 2026-11-13T21:09Z open→doing — claimed by claude (45f7aa02-18ab-49eb-8c25-6305d5317ae6)
- 2026-11-13T21:15Z doing→done — verify exit 0 @ c3adbdc+2

## comments
- 2026-11-13T21:15Z [claude (45f7aa02-18ab-49eb-8c25-6305d5317ae6)] Landed. src/cli/query_hints.rs holds a table keyed by the refused name; cli::query::block_on adds its line under the engine's message, ahead of the table and view lists, for `q` and `portfolio q` alike.
  
  The four groups in Done, and what each line says:
  - answers → an edge kind (edges WHERE kind = 'answers'); asks carries answer_gid and answer_status.
  - closed, closed_at, done_at → facts.done_at (facts.terminal_at for a drop). updated, updated_at, modified → facts.last_activity.
  - labels, label → labels is a table, with the join. docs, doc → not projected; `show <id>` prints a task's links. That line names a verb as well as tables: no table has the thing, so the verb is the only place to point.
  - group_concat → string_agg(<expr>, ', ').
  
  Added from an archive scan, each cheap once the table existed. The counts are distinct refused `q` calls whose own SQL names the field, over every era in the archive — wider than the case study's 0.5.x window, so they run higher than its figures:
  - needs, dep (10) → edge kind; graph.needs_open. deps and depends ride along unobserved.
  - to → addressed_to as written, to_repo the repo alone. This is the follow-through on mw-n33d0yx, which left `to` unanswered. It is always typed quoted (`"to" = '…'`), which the strict pattern cannot read; a looser count of commands whose output carried the refusal gives 24.
  - task_id, task, task_gid (25) → id and gid on the side tables.
  - at, ts, created_at (11) → date on comments and log, created on tasks, and the facts timestamps.
  - body (5, on comments) → comments.text. repo (6, on the side tables) → tasks and the views have it; the side tables carry gid.
  answers is the largest of any name at 75, against the case study's 40 on 0.5.x.
  
  One thing the engine did wrong that the line now replaces: for an unknown function DataFusion suggests the nearest spelling, and for group_concat that is array_concat. When the table has the right name the engine's "Did you mean" line is cut; for a function the table does not know, the engine's guess stays (pinned with a misspelt array_concat).
  
  Not covered: a name with nothing to point at gets no line, as before. Names that are columns of a view but were asked of tasks (age_h, idle_h, live, ready: one refusal each) were left out; one refusal is not evidence.
