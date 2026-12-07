---
id: mw-cvhk8n2
title: Refuse SQL that writes in q and portfolio q
parent: mw-hj3sx0k
category: core/query
seq: 60
verify: run cargo test e2e::q_refuses_statements_that_write
docs: [docs/archive/REVIEW-v0.6.0.md#critical, .claude/skills/meshwork/references/asks.md]
status: done
created: 2026-12-06T16:49Z
---
Finding 5. `src/tables.rs:126` builds a default `SessionContext` and `src/cli/query.rs:175` runs the user's SQL on it, so `COPY … TO`, `CREATE TABLE`, `CREATE EXTERNAL TABLE`, `INSERT`, `DROP TABLE` and `SET` all run and exit 0. `COPY (SELECT …) TO 'notes.txt'` replaces a file, inside the repo or out of it. The skill's frontmatter grants `q *` and `portfolio *` with no prompt, and `references/asks.md` calls `portfolio q` a pure read.

User SQL runs under `SQLOptions` with DDL, DML and statements off; the registration of the views keeps its own path. The test holds each statement refused and no file written.

## log
- 2026-12-06T16:49Z created
- 2026-12-06T17:14Z open→doing — claimed by claude (811097e7-8dbc-4108-a2a5-fb2a51f718c5)
- 2026-12-06T17:18Z doing→done — verify exit 0 @ 1e007e2+24
