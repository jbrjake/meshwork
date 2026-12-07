---
id: mw-v1wzd2y
title: Resolve a needs written under a repo's former name in the portfolio union
parent: mw-sk392hz
category: core/query
seq: 240
verify: run cargo test e2e::portfolio_ready_resolves_a_former_repo_name
docs: [docs/archive/REVIEW-v0.6.0.md#logic, docs/DESIGN-meshwork.md]
status: done
created: 2026-12-06T16:49Z
---
Finding 18, one reproduction. `qualify_ref` in `src/tables.rs` passes `repo#id` through as written and `union_session` in `src/cli/portfolio.rs` does not canonicalise it, so `needs: oldbeta#<id>` (beta registered with `aliases = ["oldbeta"]`, the target done) is ready locally and absent from `portfolio ready`. DESIGN says refs survive a rename because resolution accepts former names.

## log
- 2026-12-06T16:49Z created
- 2026-12-07T15:58Z open→doing — claimed by claude (0556ebc0-2c54-42f1-a0c9-a06a664fc481)
- 2026-12-07T16:02Z doing→done — verify exit 0 @ 7b310e8+24
