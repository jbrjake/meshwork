---
id: mw-z3cwsz7
title: Say mirror is not built before mirror push asks for anything
parent: mw-2xxacs1
category: core/cli
seq: 280
verify: run cargo test e2e::mirror_push_says_not_built_first
docs:
  - docs/pending/REVIEW-v0.6.0.md#sloppy
status: open
created: 2026-12-06T16:49Z
---
Finding 19. `src/cli/stubs.rs:27-34` runs the branch guard before the not-built error, so `mirror push` in a fresh store refuses with a `git remote set-head` or `[mirror] allow_non_default` fix, and following it earns `mirror is not built yet`.

## log
- 2026-12-06T16:49Z created
