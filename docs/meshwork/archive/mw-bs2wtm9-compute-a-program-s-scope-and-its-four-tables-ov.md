---
id: mw-bs2wtm9
title: "Compute a strand's scope and its four tables over the union, each held equal to a published SQL statement"
status: done
category: core/graph
needs: [mw-5tgsk7r]
parent: mw-nybkmst
verify: run cargo test graph::strand_rust_matches_its_sql
docs:
  - docs/archive/PROPOSAL-program-read.md
seq: 62
created: 2026-12-24T15:21Z
relates: [mw-3hdpsc4]
---

The reach and the four tables of docs/pending/PROPOSAL-program-read.md §3, as a model module
over the loaded union (no clap, no printing): from seeds (root gids and labels), the scope by
the ruled rule; then size by store and status; umbrellas with children done of all, close
date and the stores their open needs sit in; ready blockers ranked by the live members that
wait on them, each with its claim and its place among its own store's ready tasks; live asks
by answer state.

The director's condition is that the SQL is documented: each table has a published statement
led by the recursive clause, and a test holds the Rust equal to it on the linked fixture and
on `fixtures/portfolio`, as `graph::graph_rust_matches_view` holds `graph`. The clause
recurses with `UNION`; `scripts/program/recipe.py` has one that runs, and
`scripts/program/read.py` is the prototype of the tables.

Known going in: the union prime loads is not alias-canonicalised
(`registry::canonicalise_refs` runs in `src/cli/portfolio.rs`), and the statement cannot give
the place-in-queue column in one query (the engine refuses the scalar subquery), so that
column's statement is its own.

## log
- 2026-12-24T15:21Z created
- 2026-12-24T17:23Z handoff by claude (a2ed396f-6365-47d5-ae2a-f025354c7f8a)
- 2026-12-24T17:39Z handoff by claude (a2ed396f-6365-47d5-ae2a-f025354c7f8a)
- 2026-12-24T18:06Z handoff by claude (a2ed396f-6365-47d5-ae2a-f025354c7f8a)
- 2026-12-24T18:10Z open→doing — claimed by claude (ef5fbc20-6d88-413f-a2e9-d0f8291430db)
- 2026-12-24T19:13Z doing→done — verify exit 0 @ 97aa998+1

## comments
- 2026-12-24T19:13Z [claude (ef5fbc20-6d88-413f-a2e9-d0f8291430db)] Built: `src/strand.rs` (`strand::read(&[RepoStore], &Seeds) -> Strand`), the four statements in DESIGN §9 under the clause, and `graph::strand_rust_matches_its_sql`, which parses the statements out of DESIGN and runs them, so the text a session runs and the rows the binary computes cannot part. It holds the scope and each table equal, row for row and in the statement's order, on the linked fixture, on alpha+beta (the stores `fixtures/portfolio` names) and on a three-store union written for the rule's edges (`tests/suite/strand_union.rs`), whose tables the test also states by hand.
  
  Where the build left the prototype (`scripts/program/read.py`), each measured on the real union on 2026-12-24 and each in DESIGN §9's prose:
  
  - An ask out is never a ready blocker. Ready is the queue's predicate (`READY_SQL`: `addressed_to IS NULL`), so `queued` is what `ready` lists in that store. Under `marasi#ma-0qt77hj` the prototype printed 6 blockers of a 138-task queue; the sixth was `marasi#ma-tq9d0y1`, an ask tensoon holds that nobody in marasi can start, and marasi's queue is 132. The asks table counts it. 104 of the union's 1,094 graph-ready rows were asks.
  - An umbrella's stores count tasks, not edges, and only what live members of the family need. `shallan#sh-dazgywa` read "marasi 6" by edges for 2 tasks.
  - One statement a table. The handoff expected a fifth for a blocker's place in its store's queue, because the engine refuses the scalar subquery; `row_number() OVER (PARTITION BY repo …)` gives it inside the blockers statement. Two recursive CTEs in one `WITH RECURSIVE` and `string_agg(… ORDER BY …)` both run.
  - The walk over dependents is kept to the scope at every step. That equals walking the union and counting the members reached: a live task a member needs is a member, so every task on a path down from a member is one.
  - No "N of M ready" count in the model. The prototype's header had one; MW-M8 does not ask for it and no statement would hold it.
  - The module takes the union as `load_portfolio` gives it, already canonicalised, so it needs no registry. The handoff's worry was prime's union; this is a `portfolio` verb.
  
  The statements as DESIGN publishes them run under the real `portfolio q`: from `portfolio#po-g4h4x6z`, the proposal's example, they give its 10 live asks (answered 3, being answered 7), and the two blockers 21 members wait on sit 116th and 117th of marasi's 132.
  
  The test passed on its first run, so it was broken on purpose: 27 one-line breaks, 20 in the module and 7 in DESIGN's SQL, each run against it. Two survived at first. Both swapped "answered" with "being answered", and both shared fixtures hold exactly one ask in each state. The designed union now holds two asks being answered and one whose first answer by id is open while another is done; all 27 fail the test.
