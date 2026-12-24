---
id: mw-3ah4ay5
title: Give every integer and float column a JSON number in q --json — length() and row_number() come back as strings
status: done
category: core/query
discovered-from: mw-bn7aesh
verify: run cargo test e2e::q_json_types_every_number
docs:
  - docs/DESIGN-meshwork.md#6-cli-surface
seq: 62
created: 2026-12-24T19:46Z
---

`q --json` and `portfolio q --json` give a JSON number only for a 64-bit signed integer or a
64-bit float. Every other numeric column comes back as a string:

```
$ meshwork q --json "SELECT length(title) AS len, row_number() OVER (ORDER BY id) AS place, count(*) OVER () AS n FROM tasks ORDER BY id LIMIT 1"
{"data":{"columns":["len","place","n"],"rows":[["108","1",443]]}, …}
```

`length()` and `strpos()` are 32-bit, and `row_number()`, `rank()` and `dense_rank()` are
unsigned, so a count and a rank in one row differ in type. `cell_to_json` (`src/cli/query.rs`)
says integers and floats survive as their JSON types, and falls through to a string for any
width it does not name.

Found by `e2e::portfolio_strand_tables_are_the_published_sql`: the strand read's blockers
statement gives `place` from `row_number()`, so a session that runs the published statement
under `portfolio q --json` gets `"3"` where the verb's own JSON gives `3`.

The fix types every integer and float width as a number. The text rendering is unchanged.

## log
- 2026-12-24T19:46Z created
- 2026-12-24T20:10Z open→done — verify exit 0 @ 8567e57+2
