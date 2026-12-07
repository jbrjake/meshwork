---
id: mw-y9kg1x2
title: "Refuse a parent that makes a cycle, and end tree on one that arrives by merge"
parent: mw-sk392hz
category: core/graph
seq: 90
verify: run cargo test e2e::parent_cycle_is_refused_and_tree_ends
docs:
  - docs/archive/REVIEW-v0.6.0.md#logic
status: done
created: 2026-12-06T16:49Z
---
Finding 8. `src/cli/set.rs` checks only that the parent exists, so `set <id> --parent <id>` and a two-task loop are written; `src/cli/graph.rs:86-135` (`tree_json`, `render_tree_text`) recurse with no visited set and abort with a stack overflow. A self-parented task also never reaches `ready`.

## log
- 2026-12-06T16:49Z created
- 2026-12-07T03:11Z open→doing — claimed by claude (ae66bf90-bff6-4526-9bdc-0c6d0a8b22ac)
- 2026-12-07T03:16Z doing→done — verify exit 0 @ 7c91168+27
