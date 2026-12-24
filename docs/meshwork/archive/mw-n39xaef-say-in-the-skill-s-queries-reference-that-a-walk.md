---
id: mw-n39xaef
title: Say in the skill's queries reference that a walk over edges recurses with UNION — UNION ALL repeats a task once per path to it and never ends by itself
status: done
category: skill
parent: mw-nybkmst
discovered-from: mw-kjpm691
verify: contains .claude/skills/meshwork/references/queries.md /WITH RECURSIVE/
docs:
  - .claude/skills/meshwork/references/queries.md
seq: 57
created: 2026-12-24T14:33Z
---

Found while measuring the program-read proposal (mw-kjpm691), and true whatever is ruled on
it. A session that walks `edges` with a recursive CTE writes `UNION ALL`, as the 12-14 query
in portfolio's ask did, and caps the depth by guess. On a graph where two paths reach one
task the walk then repeats that task once per path: on 2026-12-24, from one root over the
portfolio union, 1,470 rows for 140 tasks capped at depth 6 and 27,033 at depth 10. With
`UNION` the engine drops a row it has already produced, the walk ends by itself, and no depth
column or cap is needed (`RecursiveQuery: is_distinct=true` in the plan; the same 140 tasks).

`references/queries.md` says nothing of recursion today. One clause there, where a session
that is about to write a query past one table already reads: recurse with `UNION`, and name
the columns in the first arm (the refusal for a column list is the other half, built in
mw-2gxezkc). `scripts/program/recipe.py` holds a working clause to take the words from.

Keep it to a clause: the reference is 3,155 bytes and every session that opens it pays for
each one.

## log
- 2026-12-24T14:33Z created
- 2026-12-24T16:38Z open→doing — claimed by claude (a2ed396f-6365-47d5-ae2a-f025354c7f8a)
- 2026-12-24T17:56Z doing→open
- 2026-12-24T18:06Z open→done — verify exit 0 @ ecfcc5c
