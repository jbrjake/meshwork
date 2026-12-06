---
id: mw-p1egakv
title: "Refuse a package= or target= value that starts with a dash, and spawn the joined flag form"
parent: mw-hj3sx0k
category: core/verify
seq: 10
verify: run cargo test e2e::scoping_value_refuses_a_leading_dash
docs: [docs/pending/REVIEW-v0.6.0.md#critical, docs/DESIGN-meshwork.md#12b-trust-boundary-verify-is-untrusted-input-ruled-2026-08-07]
status: open
created: 2026-12-06T16:49Z
handoff: |
  This is the first of 30 fix tasks from the adversarial review of v0.6.0;
  `tree` on the root above this task's parent shows all of them, and
  docs/pending/REVIEW-v0.6.0.md holds each finding with its file and line.
  The five under the critical umbrella come first by seq. Nothing is fixed
  yet: the review session only reproduced and filed.
  
  This task: `src/verify_dsl.rs:354` checks a `package=`/`target=` value
  with `class_ok(value, "_-")`, which takes a leading dash, and
  `spawn_argv` in `src/verify_exec.rs:185-188` pushes flag and value as
  two argv elements. Proven by reproduction: `run cargo test package=demo
  package=--config <toml under docs/meshwork/> <filter>` runs the toml's
  `runner` at `start` and at `close` with no approval, because cargo's
  `-p` takes an optional value and the ride-along guard counts a
  store-only delta as safe. Both halves are wanted: refuse the dash at
  parse, and spell `--package=<v>` / `--test=<v>` at spawn.
  `fixtures/verify-dsl/corpus.txt` is the golden for the grammar and
  changes only by bless. The same defect is in v0.5.3.
  
  Three sibling tasks hold a question in their bodies that is the
  director's to settle before code: the claims identity one, the
  director-question-on-close one, and the cargo install one. Put each to
  him when you reach it.
  
  The review's reproductions were scratch scripts and are not kept; each
  task body says what to drive.
---
Finding 1. `src/verify_dsl.rs:354` checks a scoping value with `class_ok(value, "_-")`, which takes a leading dash; `src/verify_exec.rs:185-188` pushes it as its own argv element after `-p`/`--test`. `run cargo test package=demo package=--config <toml under docs/meshwork/> <filter>` makes cargo read a config whose `runner` is a shell, at `start` and at `close`, with no approval and no lint finding.

The fix has two halves: the parser refuses a value that starts with `-`, and the executor spells `--package=<v>` / `--test=<v>` so a value can never stand as a flag. The test drives a store-only merge carrying the verify and holds that nothing is spawned; `--release` and `--help` as values refuse the same way.

## log
- 2026-12-06T16:49Z created
- 2026-12-06T16:51Z handoff by claude (edf6f6a1-f4a2-46d1-aab6-fc33f5e541bf)
- 2026-12-06T16:52Z handoff by claude (edf6f6a1-f4a2-46d1-aab6-fc33f5e541bf)
