---
id: mw-f5mcp7g
title: Make the pulse's owed to others and ready --for agree on what this store owes a repo
parent: mw-nybkmst
category: core/graph
verify: run cargo test e2e::owed_to_others_agrees_with_ready_for
seq: 54
docs:
  - docs/DESIGN-meshwork.md#6-cli-surface-complete-for-v1-anything-not-here-is-a-non-goal
status: done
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
- 2026-12-24T14:03Z open→doing — claimed by claude (980460d8-9b1e-4f7d-b6d8-f7eb843ff39d)
- 2026-12-24T14:16Z doing→done — verify exit 0 @ a752fcd+1

## comments
- 2026-12-24T14:16Z [claude (980460d8-9b1e-4f7d-b6d8-f7eb843ff39d)] What it turned on: prime computed the pulse over this store's files alone, and the edge is in the other store's. The union prime already loads for the inbox has it. addressed::waited_on reads it once for the count and for ready --for. stats still reads one store and says 0; mw-20317vg decides whether it says so. Checked on the portfolio on 2026-12-24: the union's pulse gives portfolio 1, marasi 9, meshwork 0, and prime here says 0.
