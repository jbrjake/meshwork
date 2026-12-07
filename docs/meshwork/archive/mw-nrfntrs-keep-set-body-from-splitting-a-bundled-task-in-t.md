---
id: mw-nrfntrs
title: Keep set --body from splitting a bundled task in two
parent: mw-sk392hz
category: core/store
seq: 260
verify: run cargo test e2e::set_body_in_a_bundle_mints_no_task
docs:
  - docs/archive/REVIEW-v0.6.0.md#logic
status: done
created: 2026-12-06T16:49Z
---
Finding 18, one reproduction. `Located::write` (`src/archive.rs:256`) lacks the split-back check `compact` makes at `:401`. `set --body` on a bundled task whose new body shows an unfenced `---` and `id:` example adds a task to the store: the count rose by one, the example's id appeared in `ready`, and the real task's log went to it.

## log
- 2026-12-06T16:49Z created
- 2026-12-07T16:10Z open→doing — claimed by claude (0556ebc0-2c54-42f1-a0c9-a06a664fc481)
- 2026-12-07T16:14Z doing→done — verify exit 0 @ 62581fe+23
