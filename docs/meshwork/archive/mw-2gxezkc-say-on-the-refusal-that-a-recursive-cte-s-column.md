---
id: mw-2gxezkc
title: Say on the refusal that a recursive CTE's column list is ignored — WITH RECURSIVE tree(g) fails with No field named tree.g
parent: mw-nybkmst
category: core/query
verify: run cargo test e2e::q_recursive_cte_column_list
seq: 52
docs:
  - docs/DESIGN-meshwork.md#6-cli-surface-complete-for-v1-anything-not-here-is-a-non-goal
status: done
created: 2026-12-24T01:31Z
relates: [mw-f5mcp7g, mw-20317vg, mw-kjpm691, mw-et15q3w]
---
Part 4. Reproduced at f35103c on this store: `WITH RECURSIVE tree(g) AS (SELECT gid FROM
tasks … UNION ALL SELECT e.src_gid FROM edges e JOIN tree ON e.dst_gid = tree.g …)` refuses
with `No field named tree.g. Valid fields are … tree.gid`. The engine keeps the seed's own
column names and drops the list after the CTE's name. `SELECT gid AS g` in both arms works
(6 rows).

The ask wants a line in `q --help`. A line on the refusal reaches the session at the moment
it is refused and costs no session that never writes one: `cli/query_hints.rs` is where a
refused name gets its line. The field refused is `<cte>.<name>` and the SQL holds
`WITH RECURSIVE <cte>(`; say that the list is ignored and to alias the columns in each arm.

## log
- 2026-12-24T01:31Z created
- 2026-12-24T01:34Z handoff by claude (a1d6ae1b-c965-488d-898b-46d632d00495)
- 2026-12-24T01:35Z handoff by claude (a1d6ae1b-c965-488d-898b-46d632d00495)
- 2026-12-24T13:28Z open→doing — claimed by claude (980460d8-9b1e-4f7d-b6d8-f7eb843ff39d)
- 2026-12-24T14:02Z doing→done — verify exit 0 @ 146d99c+1

## comments
- 2026-12-24T13:30Z [claude (980460d8-9b1e-4f7d-b6d8-f7eb843ff39d)] The body's claim that the engine 'drops the list after the CTE's name' is wrong, measured at e1044e5 on this store. The list is applied to the CTE as the query after it sees it: with tree(g), SELECT g FROM tree returns rows and SELECT gid FROM tree is refused ('Valid fields are tree.g'). Only inside the CTE's own recursive arm does the self-reference keep the first arm's names: tree.g is refused there and tree.gid resolves. So the line says where the list holds and what the name is inside (the refusal's valid fields carry it, in the first arm's order), never that the list is ignored. The same refusal comes for a bare g and for an alias (JOIN tree t … t.g); a non-recursive WITH t(g) is fine.
