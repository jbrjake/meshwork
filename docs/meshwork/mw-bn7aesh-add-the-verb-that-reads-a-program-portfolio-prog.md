---
id: mw-bn7aesh
title: "Add the verb that reads a strand — portfolio strand, seeds as root tasks and labels, text and --json, with its skill line, grant, DESIGN row and perf row"
status: open
category: core/graph
needs: [mw-bs2wtm9]
parent: mw-nybkmst
verify: run cargo test e2e::portfolio_strand
docs:
  - docs/archive/PROPOSAL-program-read.md
seq: 64
created: 2026-12-24T15:21Z
blocked-reason:
relates: [mw-3hdpsc4]
handoff: | # 2026-12-24T19:14Z claude (ef5fbc20-6d88-413f-a2e9-d0f8291430db)
  The model under this verb is built and held to its SQL: commit 97aa998,
  2026-12-24, the gate green in all nine sections. The task this one needs
  closed on it. This task is the verb over the model and nothing else. All
  of mw-nybkmst's work is local and unpushed.
  
  What exists:
  - `src/strand.rs`: `strand::read(&[RepoStore], &Seeds) -> Strand`.
  `Seeds { roots, labels }`; `Strand { scope, size, umbrellas, blockers,
  asks }`, each table in the order its statement gives. No clap, no
  printing. It takes the union as `load_portfolio(false)` in
  `src/cli/portfolio.rs` gives it: `registry::canonicalise_refs` has run
  there, so the module needs no registry.
  - DESIGN §9, "The strand read": the clause and four statements, one a
  table. `graph::strand_rust_matches_its_sql`
  (`tests/suite/graph_strand.rs`) parses them out of the document and runs
  them, so a statement is edited in DESIGN and nowhere else.
  - `tests/suite/strand_union.rs`: a three-store union (east, west, north)
  with `ROOT` and `LABEL`. Its scope (20 tasks) and its four tables are
  stated by hand in that test. The e2e can write the same union, put a
  `repos.toml` over it and expect those rows.
  
  What the model decided, each in DESIGN §9's prose and pinned by the
  test. The closing comment on the task this one needs has the
  measurements:
  - An ask out is never a ready blocker, and `queued` is what `ready`
  lists in that store.
  - An umbrella's stores count tasks, not edges, and only what live
  members of the family need.
  - One statement a table: the place in the queue is a window function, so
  there is no fifth.
  - No "N of M ready" count. The prototype's header had one, and MW-M8
  does not ask for it.
  
  What remains:
  - The verb in `src/cli/portfolio.rs`, a pure read:
  `load_portfolio(false)`, as `q` does. How a seed is spelt is open. A
  root is a `repo#id`. `prime` and `ready` already spell a label `--label
  <l>`; the proposal's scripts wrote `label:<l>`. Say which in the DESIGN
  §6 row.
  - A root that names no task is not in `Strand.scope`. Refuse it by name,
  or the read prints a narrower strand as if it were the whole one.
  - The first line: the seeds, and what the scope came to (tasks, stores,
  live), all from `size`.
  - Text: titles cut at 56 bytes as the proposal's sample is, the blockers
  capped as `portfolio ready` caps its rows; `--json` whole.
  - Adopters cannot read DESIGN, and MW-M8 says a session can run and
  adapt the statements. They need a home a session has:
  `references/queries.md` or `references/asks.md` in the skill. A copy
  there is held to DESIGN's by a test, or it drifts.
  - With the verb: its DESIGN §6 row and `e2e::cli_surface_frozen`
  re-blessed; the skill line and both `allowed-tools` forms; a perf row
  beside `portfolio_20_repos` (the model calls `graph::compute` over the
  whole union for `ready` and `place`); TRACE's MW-M8 row to `done`; the
  sentence in DESIGN §9 that says MW-M8 stays planned until the verb; the
  release-notes line.
  - Then `close mw-nybkmst` (`children done`), which answers
  portfolio#po-yjxepa2.
  
  Rules this build paid for:
  - A test that passes on its first run proved little here. Both shared
  fixtures hold one ask in each answer state, so swapping two states
  changed nothing; the designed union is asymmetric for that reason. Break
  the code a line at a time and watch the test fail before trusting it.
  - A break that leaves a variable unused fails the build, not the test:
  warnings are errors. Break behaviour (`&& false`, `|| true`).
  - The gate's perf section fails under the load of the director's other
  work on this machine (mw-3hdpsc4). Run the gate once; on a perf-only
  failure with the machine loaded, close on the other sections and say so
  in the commit with the medians and the load. CLAUDE.md's session ritual
  has the rule and his words.
---

The verb over the model: seeds as arguments (root tasks and labels, any number of each), a
pure read like `portfolio q` (never touches `sequence.md`), text clamped as the proposal's
sample is and `--json` whole. Its first line says what the seeds were and what the scope
came to, so nobody reads a narrow scope as the whole strand.

It lands whole or not at all: its row in DESIGN §6 (the surface test reads it), its line in
the skill's `references/asks.md` and both `allowed-tools` forms in SKILL.md's frontmatter, a
perf row beside `portfolio_20_repos`, TRACE, and the release-notes line an adopter needs.

The director named it on 2026-12-24: `portfolio strand`. A strand is the scope the seeds
reach. The read does not mark the ready blockers `sequence.md` does not place: every column
it prints has a published SQL statement, and SQL cannot see that file.

## log
- 2026-12-24T15:21Z created
- 2026-12-24T15:22Z open→blocked — a question for the director: The program read is ruled in as a verb. What is it called (portfolio program is the proposal's placeholder), and does it mark the ready blockers that sequence.md does not place? Recommended: portfolio program, and yes, one mark on the blocker's line, since the union pipeline already holds the overlay.
- 2026-12-24T16:46Z blocked→open — director answered
- 2026-12-24T19:14Z handoff by claude (ef5fbc20-6d88-413f-a2e9-d0f8291430db)
- 2026-12-24T19:14Z handoff by claude (ef5fbc20-6d88-413f-a2e9-d0f8291430db)

## comments
- 2026-12-24T15:55Z [claude (a2ed396f-6365-47d5-ae2a-f025354c7f8a)] The director, 2026-12-24, on the verb's name (his words, this session's transcript): *"i am not so hot on 'program' as the name. off the cuff i'd prefer 'initiative' but would love other options. cluster? forest is a little too cheesy but the idea of a group of trees logically works for me. it's just a tree of trees. maybe some kind of thread/yarn metaphor? skein?"*
  
  Not a ruling: `program` is out of favour, `initiative` is his first lean, and he asked for options. The second half of the held question (whether the read marks the ready blockers `sequence.md` does not place) is unanswered. The task stays blocked on both.
- 2026-12-24T16:46Z [claude (a2ed396f-6365-47d5-ae2a-f025354c7f8a)] director, asked "The program read is ruled in as a verb. What is it called (portfolio program is the proposal's placeholder), and does it mark the ready blockers that sequence.md does not place? Recommended: portfolio program, and yes, one mark on the blocker's line, since the union pipeline already holds the overlay.": "On the name, of initiative, strand, skein and portfolio tree: "strand". On marking the ready blockers sequence.md does not place: "No mark"."
