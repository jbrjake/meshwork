---
id: mw-p1egakv
title: "Refuse a package= or target= value that starts with a dash, and spawn the joined flag form"
parent: mw-hj3sx0k
category: core/verify
seq: 10
verify: run cargo test e2e::scoping_value_refuses_a_leading_dash
docs: [docs/archive/REVIEW-v0.6.0.md#critical, docs/DESIGN-meshwork.md#12b-trust-boundary-verify-is-untrusted-input-ruled-2026-08-07]
status: done
created: 2026-12-06T16:49Z
---
Finding 1. `src/verify_dsl.rs:354` checks a scoping value with `class_ok(value, "_-")`, which takes a leading dash; `src/verify_exec.rs:185-188` pushes it as its own argv element after `-p`/`--test`. `run cargo test package=demo package=--config <toml under docs/meshwork/> <filter>` makes cargo read a config whose `runner` is a shell, at `start` and at `close`, with no approval and no lint finding.

The fix has two halves: the parser refuses a value that starts with `-`, and the executor spells `--package=<v>` / `--test=<v>` so a value can never stand as a flag. The test drives a store-only merge carrying the verify and holds that nothing is spawned; `--release` and `--help` as values refuse the same way.

## log
- 2026-12-06T16:49Z created
- 2026-12-06T16:51Z handoff by claude (edf6f6a1-f4a2-46d1-aab6-fc33f5e541bf)
- 2026-12-06T16:52Z handoff by claude (edf6f6a1-f4a2-46d1-aab6-fc33f5e541bf)
- 2026-12-06T16:55Z open→doing — claimed by claude (811097e7-8dbc-4108-a2a5-fb2a51f718c5)
- 2026-12-06T16:59Z doing→done — verify exit 0 @ 1d16cb0+28
