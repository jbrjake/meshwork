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
status: open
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
