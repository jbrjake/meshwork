---
id: mw-z3cwsz7
title: Say mirror is not built before mirror push asks for anything
parent: mw-2xxacs1
category: core/cli
seq: 280
verify: run cargo test e2e::mirror_push_says_not_built_first
docs:
  - docs/pending/REVIEW-v0.6.0.md#sloppy
status: done
created: 2026-12-06T16:49Z
---
Finding 19. `src/cli/stubs.rs:27-34` runs the branch guard before the not-built error, so `mirror push` in a fresh store refuses with a `git remote set-head` or `[mirror] allow_non_default` fix, and following it earns `mirror is not built yet`.

## log
- 2026-12-06T16:49Z created
- 2026-12-07T16:18Z open→doing — claimed by claude (0556ebc0-2c54-42f1-a0c9-a06a664fc481)
- 2026-12-07T16:21Z doing→done — verify exit 0 @ 848eaa1+22
