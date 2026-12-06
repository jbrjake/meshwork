---
id: mw-j79eab8
title: "Drop a duplicated block key with its lines, in lint --fix"
parent: mw-sk392hz
category: core/lint
seq: 200
verify: run cargo test e2e::fix_drops_a_duplicated_block_whole
docs:
  - docs/pending/REVIEW-v0.6.0.md#logic
status: open
created: 2026-12-06T16:49Z
---
Finding 16, one reproduction. `src/cli/lint_fix.rs:306-334` removes the key line of a duplicated block key and leaves its lines, which attach to the key above: verify became `exists README.md - docs/other.md` under a log line saying `kept the first value`; with `seq:` above, the file stays invalid while the run reports it fixed; two `handoff: |` blocks are joined.

## log
- 2026-12-06T16:49Z created
