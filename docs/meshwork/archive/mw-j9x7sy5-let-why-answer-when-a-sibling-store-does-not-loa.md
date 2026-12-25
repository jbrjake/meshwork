---
id: mw-j9x7sy5
title: Let why answer when a sibling store does not load — one bad config.toml in the portfolio fails why for every task here
parent: mw-vzd5c00
category: core/graph
seq: 40
verify: run cargo test e2e::why_answers_when_a_sibling_store_does_not_load
docs:
  - docs/DESIGN-meshwork.md#5-canned-verbs--frozen-sql
status: done
created: 2026-12-25T15:20Z
---
`why <id>` is a single-store verb. Since 5865dfc it loads every registered store
for its placement line (`placement_rows`, src/cli/graph.rs:260, calls
`registry::load_stores(registry)?`), and `load_stores` returns `Err` for a store
that is present and does not load. So one sibling's `config.toml` fails `why`
for every task here:

```
alpha$ meshwork why az-a7t2        # beta's config.toml says format = 99
meshwork: beta: bad config …/beta/docs/meshwork/config.toml: store format 99 is
newer than this binary understands (max 2) — upgrade meshwork       (exit 1)
```

v0.6.0 on the same fixture answers (`nothing blocking …`, exit 0), and at HEAD
`ready`, `show` and `prime` still answer: `prime` reads the union through
`addressed::union()`, which is best-effort. A sibling on a newer format is the
ordinary case of projects that pin different releases.

The same load is what `why` now costs. On the 18-store portfolio, release
builds, the same minute, load 28: v0.6.0 0.02–0.07 s, HEAD 0.57–0.60 s.

**Done when** `why` answers from its own store when the union does not load,
and its placement line says what it was counted over: `over N of M stores` is
there already, and a store that failed to load is one of the M not read.
`e2e::why_answers_when_a_sibling_store_does_not_load` holds it.

## log
- 2026-12-25T15:20Z created
- 2026-12-25T16:58Z open→doing — claimed by claude (7eda1ecb-7a51-4c63-93fb-c41f980dc8a5)
- 2026-12-25T17:12Z doing→done — verify exit 0 @ 0fec179+2

## comments
- 2026-12-25T17:12Z [claude (7eda1ecb-7a51-4c63-93fb-c41f980dc8a5)] Built as filed. `why` takes its placement from the stores that load (`registry::load_readable_stores`), and the line it already had says how many that was: with alpha on `format = 99` and gamma not checked out, beta's `why` reads `over 1 of 3 stores` where it read `over 2 of 3`. Nothing goes to stderr: the sibling's trouble is not this verb's to report, and `portfolio q` still refuses the store by name.
  
  The strict loader is now the lenient one plus a refusal, so the two cannot drift. One thing the new test holds that nothing held before: with the strict loader made lenient, the whole `e2e::portfolio_*` set stayed green, and only this test's last assertion failed.
  
  The cost the body measured is answered for the common case. The union is read only for an answer that carries a placement, so a blocked task's `why` reads no other store. Measured on this machine's 18-store portfolio, debug build, load about 20: `why` on a blocked task 0.03 s; on a ready one 0.5 s, as before. A ready task's `why` still pays for the union, because its placement line is the union's row. Not built: a cheaper way to count that row.
