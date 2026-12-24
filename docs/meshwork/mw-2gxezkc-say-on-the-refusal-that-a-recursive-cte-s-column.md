---
id: mw-2gxezkc
title: Say on the refusal that a recursive CTE's column list is ignored — WITH RECURSIVE tree(g) fails with No field named tree.g
parent: mw-nybkmst
category: core/query
verify: run cargo test e2e::q_recursive_cte_column_list
seq: 52
docs:
  - docs/DESIGN-meshwork.md#6-cli-surface-complete-for-v1-anything-not-here-is-a-non-goal
status: open
created: 2026-12-24T01:31Z
relates: [mw-f5mcp7g, mw-20317vg, mw-kjpm691, mw-et15q3w]
handoff: | # 2026-12-24T01:35Z claude (a1d6ae1b-c965-488d-898b-46d632d00495)
  Four of the five inbound asks were answered on 2026-12-23, each on its
  own green gate, all
  local and unpushed: sazed#sa-3y4me09 (d792581), tensoon#te-cd6a4tf
  (3553a2d),
  tensoon#te-tvnfah8 (4b175d8) and tensoon#te-gcxqbfp (4aa2c8c). The
  fifth,
  portfolio#po-yjxepa2, is the tree under mw-nybkmst, and this task is its
  first step. Nothing
  under it is built.
  
  This task, as far as it is proven:
  - Reproduced at f35103c: `WITH RECURSIVE tree(g) AS (SELECT gid FROM
  tasks … UNION ALL SELECT
  e.src_gid FROM edges e JOIN tree ON e.dst_gid = tree.g …)` refuses
  with `No field named
  tree.g. Valid fields are … tree.gid`; `SELECT gid AS g` in both arms
  returns rows.
  - The line belongs on the refusal, in `src/cli/query_hints.rs`:
  `pointing_line` already
  reads the refused field through `reached_for::field_not_found`. That
  returns the bare name,
  so the relation has to be read from the same
  `SchemaError::FieldNotFound` (its column
  carries `tree`), and matched to `WITH RECURSIVE tree(` in the SQL, which
  `pointing_line`
  is not handed today.
  - Red first, in `tests/suite/e2e_q_help.rs` beside the SIMILAR TO test;
  `names_store()` has
  a parent and a need to recurse over.
  - DESIGN §6's `q` row gains the clause, and TRACE's MW-C1 row the test.
  
  Then, in order: mw-f5mcp7g (owed to others against `ready --for`),
  mw-20317vg (the counts in
  `why` and prime, which needs it) and mw-kjpm691 (the proposal in
  docs/pending/ for the
  director: the surface is frozen, so the shape of the one read is his).
  Their bodies' "where
  to look" lines come from a grep of the names, not a reading of the code.
  
  Held for the director since this session: mw-et15q3w, tensoon's second
  question.
  
  The loop that worked four times: red test, code, `cargo fmt`, `cargo
  clippy --all-targets`,
  `./scripts/smoke.sh`, `./scripts/check-readme-transcripts.sh`, then
  `./verify_meshwork.sh` in
  the background (about 4.5 minutes; no source edit while it runs), commit
  the code, `close`,
  commit the store.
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
