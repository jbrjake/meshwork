---
id: mw-fvgzd5b
title: Give the verify grammar a children done arm — an umbrella closes when no child is live — and print the live children on a refused close
category: core/verify
seq: 580
verify: run cargo test verify_children_done_arm
docs:
  - docs/CASE-STUDY-sessions-on-0.5.md#65-things-sql-showed-are-missing-verb--view
  - docs/CASE-STUDY-sessions-on-0.5.md#5-sql-in-the-wild
  - .claude/skills/meshwork/references/verifies.md#shapes
status: open
created: 2026-11-13T20:19Z
relates: [mw-pepfjnw]
parent: mw-1z01ga4
---

The store's umbrella shape is a legacy-shell verify —
`q "SELECT live_children FROM graph WHERE id = '<id>'" --json`, read for `"rows":[[0]]`
(`references/verifies.md`) — so every umbrella close sits behind the approval gate, and when one
is refused the agent re-runs the query by hand to see which child failed it. Fifteen coded records
in the case study are SQL quoted inside a shell verify.

The owner asked for this task on 2026-11-13 — "also add tasks for the items in section 6.5 and
6.6" — and ruled its form the same day: asked whether to build `q "<sql>" rows=0`, `children
done`, or both, he chose "children done only". No SQL enters the verify grammar.

Done:

- `children done` parses as a predicate, alone or inside `all(…)`, and passes when the task has no
  live child. It runs in-process: no shell, no approval gate.
- A task that has never had a child is refused, not passed — as `lacks` refuses a missing file —
  so the arm cannot be green before the work exists.
- A close it refuses prints the live children: id, status, title.
- `verify --help`, DESIGN's grammar, the SKILL.md grammar block and the umbrella shape in
  `references/verifies.md` carry the arm in the same commit.
- This store's live umbrellas are recast to the arm, so `verify-shell` stops naming them.

Verifies that count the rows of some other query — the change-feed check a triage task closes on —
stay legacy shell. The upstream-closures view is where that idiom gets a home.

## log
- 2026-11-13T20:19Z created
