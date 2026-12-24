---
id: mw-bs2wtm9
title: "Compute a strand's scope and its four tables over the union, each held equal to a published SQL statement"
status: open
category: core/graph
needs: [mw-5tgsk7r]
parent: mw-nybkmst
verify: run cargo test graph::strand_rust_matches_its_sql
docs:
  - docs/archive/PROPOSAL-program-read.md
seq: 62
created: 2026-12-24T15:21Z
relates: [mw-3hdpsc4]
handoff: | # 2026-12-24T17:39Z claude (a2ed396f-6365-47d5-ae2a-f025354c7f8a)
  Portfolio's ask po-yjxepa2 on 2026-12-24: parts 1, 2 and 4 are built and
  part 3 is ruled and
  named. Three tasks before this one under mw-nybkmst are finished and
  committed: part 1
  (5865dfc: `why` and prime's `unlocks most` read the union's rows,
  `graph::rows_in_union`),
  the skill's `UNION` clause (5e6be08) and the ruling's documents
  (195bebe). If one of them is
  not `done` when you read this, no work is owed on it, only `close` after
  a green gate: two
  whole gates on 195bebe passed every section but perf, at load 40 to 60
  from other work on the
  machine. All of it is local and unpushed.
  
  The director, in this session's question dialog: the read is a
  *"strand"* (`portfolio strand`),
  and on marking the ready blockers `sequence.md` does not place, *"No
  mark"*. Both are on
  mw-bn7aesh's answered line. REQUIREMENTS §3 holds the scope ruling and
  MW-M8 the requirement;
  DESIGN §9 has the paragraph and the recursive clause; TRACE has MW-M8
  `planned`.
  
  This task is the model, no verb: a module with no clap and no printing
  (`src/strand.rs`) that
  takes seeds (root gids and labels) and the loaded union and gives the
  scope and the four
  tables of MW-M8, each held equal to a published SQL statement by
  `graph::strand_rust_matches_its_sql`, on the linked fixture and on
  `fixtures/portfolio`.
  
  Proven:
  - DESIGN §9's clause runs under `portfolio q` as written, with a root
  arm and a label arm. From
  `meshwork#mw-nybkmst` it gives the 9 tasks `tree` gives.
  - The union a verb loads is not alias-canonicalised.
  `graph::compute_over` takes
  `&[&RepoStore]` and a `canon` closure, and `Registry::canonical_ref` is
  public:
  `rows_in_union` is the pattern for reading the union without mutating
  it.
  - `scripts/program/recipe.py` has four statements that run and `read.py`
  the tables as the
  proposal printed them.
  
  What remains, and where the recipe falls short of MW-M8:
  - Ready blockers are ranked by the live members of the scope that wait
  on each. The recipe
  ranks by the union's `unlock`, which counts tasks outside the scope. The
  statement needs a
  walk over dependents kept to the scope.
  - A blocker's place among its own store's ready tasks is its own
  statement: the engine
  refuses the scalar subquery.
  - The umbrellas table needs the stores each one's open needs sit in. The
  recipe has no such
  column.
  - Publish the four statements in DESIGN §9 under the clause, in the
  commit that adds the
  Rust. The paragraph there says they join it with the code.
  - No `sequence.md` column anywhere: the read prints nothing SQL cannot
  see.
  
  Then mw-bn7aesh, the verb: its DESIGN §6 row with
  `e2e::cli_surface_frozen` re-blessed, the
  line in the skill's `references/asks.md` and both `allowed-tools` forms,
  a perf row beside
  `portfolio_20_repos`, TRACE's MW-M8 row to `done`.
  
  The gate on this machine: section 7 fails under the load of the
  director's other work, on
  code that has not slowed (mw-3hdpsc4 is the task to fix the
  measurement). He will not have
  work held for a quiet machine. After two perf-only failures, start one
  background job that
  loops `PATH="$PWD/tests/bin:$PATH" cargo test --release -- --ignored
  --test-threads=1 perf::`
  with 75 seconds between tries and runs `./verify_meshwork.sh` once it
  passes, and go on with
  the next task. On 2026-12-24 it passed on the third probe. Edit no
  tracked file while the
  whole gate runs: the job should leave a marker to check before each
  edit.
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
