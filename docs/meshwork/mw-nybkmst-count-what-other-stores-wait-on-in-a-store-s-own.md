---
id: mw-nybkmst
title: "Count what other stores wait on in a store's own reads, and answer what holds a program up in one read"
category: core/graph
answers: portfolio#po-yjxepa2
verify: children done
seq: 50
docs:
  - docs/DESIGN-meshwork.md#6-cli-surface-complete-for-v1-anything-not-here-is-a-non-goal
status: open
created: 2026-12-24T01:31Z
---
portfolio#po-yjxepa2, in its four parts, one child each. The ask and its two comments carry the
evidence: on 2026-12-14 `why po-zbj8683` said `unlocks 0` of a task 51 tasks in four stores
waited on, and on 2026-12-15 a program's status took 21 `portfolio q` calls, four refused. The
director, 2026-12-15, quoted in the ask's second comment: "It is absurd for you to not be able
to readily answer something like this with meshwork."

`portfolio q` over `graph` already has the right numbers (`unlock` 51, `depth` 22). The
store's own reads do not consult the union, though prime loads it for the inbox.

Order: the refusal (small), the two counts, then the proposal, which is the director's to rule.

## log
- 2026-12-24T01:31Z created
