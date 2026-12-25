---
id: mw-j9x7sy5
title: Let why answer when a sibling store does not load — one bad config.toml in the portfolio fails why for every task here
parent: mw-vzd5c00
category: core/graph
seq: 40
verify: run cargo test e2e::why_answers_when_a_sibling_store_does_not_load
docs:
  - docs/DESIGN-meshwork.md#5-canned-verbs--frozen-sql
status: open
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
