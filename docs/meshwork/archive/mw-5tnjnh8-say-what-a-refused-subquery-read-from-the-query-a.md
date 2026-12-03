---
id: mw-5tnjnh8
title: Say what a refused subquery read from the query around it — id IN (SELECT id FROM edges …) ends in an engine dump because edges has no id
status: done
category: cli/q
verify: run cargo test q_refused_subquery_says_what_it_read_from_the_outer_query
docs:
  - docs/DESIGN-meshwork.md#4-tables-the-sql-contract
seq: 70
created: 2026-12-03T03:53Z
---

`q` refuses a subquery that names a column its own relation does not have with the engine's
debug dump and nothing else. SQL reads the unqualified name from the query around it, the engine
cannot run the result, and the refusal says neither which name nor which relation:

    $ meshwork q "SELECT id FROM tasks WHERE id IN (SELECT id FROM edges WHERE kind = 'needs')"
    meshwork: This feature is not implemented: Physical plan does not support logical expression InSubquery(InSubquery { expr: Column(Column { relation: Some(Bare { table: "tasks" }), name: "id" }), subquery: <subquery>, negated: false })

Observed 2026-12-02 at 7acd2b6 and on the v0.5.3 release binary, in scratch stores. On v0.5.3 the
same refusal met `id IN (SELECT id FROM labels …)` and `… FROM comments`; both run at 7acd2b6,
where the side tables carry `id` (mw-n33d0yx). What is left is every relation that lacks the
name asked: `edges`, `repos`, a view.

The refusal says what was read and from where: the name, the relation the subquery is over with
the columns it has, and the table the name was taken from. `q` and `portfolio q`. A correlated
subquery the engine runs today is untouched, and so is every query that plans today.

Not here: a subquery that reads an outer column by accident and still runs, such as
`EXISTS (SELECT 1 FROM edges WHERE id = 'x')`, returns what SQL says it returns. Nothing in the
plan tells it from a correlation written on purpose.

The owner, 2026-12-02, in session, of this failure as first reported on `labels`: "if the labels
query is broken it needs to be fixed not left unmentioned."

## log
- 2026-12-03T03:53Z created
- 2026-12-03T03:55Z open→doing — claimed by claude (408f420b-f6c8-49ec-91c7-7fc6aa6bed40)
- 2026-12-03T04:00Z doing→done — verify exit 0 @ 74e5219+13

## comments
- 2026-12-03T04:00Z [claude (408f420b-f6c8-49ec-91c7-7fc6aa6bed40)] Landed as 74e5219. `cli::query_hints::outer_read` rebuilds the refusal from the logical plan when the engine's message carries `does not support logical expression` and a subquery of the plan reads, from outside itself, a name none of the relations it scans has. `execute` calls it only on an error, so a query that runs is planned once. `e2e::q_refused_subquery_says_what_it_read_from_the_outer_query` was red on the engine's dump before the change; with the exception in `run_typed_query` switched off it went red again on `No field named src`, the stale refusal the retry would otherwise report. Gate: all nine sections on the tree that became 74e5219. Left as it was, on purpose: a subquery whose outer column shares its name with one of its own relations' (`t.id IN (SELECT t.id FROM labels l)`) keeps the engine's message, since nothing in the plan says which subquery the engine refused when more than one reads outward; and a slip that still runs (`EXISTS (SELECT 1 FROM edges WHERE id = 'x')`) is not detectable without refusing `EXISTS (… WHERE e.src_gid = t.gid)`, where `gid` is no column of `edges` either. Checked on the v0.5.3 release binary in a scratch store: `id IN (SELECT id FROM <t>)` is refused there for each of labels, comments, log and covers, and runs at 74e5219.
