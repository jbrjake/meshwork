---
id: mw-f5mcp7g
title: Make the pulse's owed to others and ready --for agree on what this store owes a repo
parent: mw-nybkmst
category: core/graph
verify: run cargo test e2e::owed_to_others_agrees_with_ready_for
seq: 54
docs:
  - docs/DESIGN-meshwork.md#6-cli-surface-complete-for-v1-anything-not-here-is-a-non-goal
status: open
created: 2026-12-24T01:31Z
---
Part 2. In portfolio at d63fd53 prime's graph line said `owed to others 0` while
`ready --for marasi` listed po-030k5ee and po-zbj8683. DESIGN (the scoped queue) calls that set
"the pulse's `owed to others`, taken per repo", so the two must be one count.

Where to look: `src/pulse.rs` counts `owed_foreign` from `graph.needed_by_foreign` over the
store's own tables, where no other store's `needs` edge exists; `ready --for` (`cli/scope.rs`)
reads the registry. Not yet read closely: which of the two the local session can see without
the union, and what prime's 100 ms gate allows. Red first, on two linked stores
(`fixtures/` has a `linked/` pair).

## log
- 2026-12-24T01:31Z created
