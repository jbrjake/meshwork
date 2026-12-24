---
id: mw-bn7aesh
title: "Add the verb that reads a strand — portfolio strand, seeds as root tasks and labels, text and --json, with its skill line, grant, DESIGN row and perf row"
status: done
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
- 2026-12-24T19:37Z open→doing — claimed by claude (8e23e6da-d453-4d8e-8d89-7cfe26bfbdf1)
- 2026-12-24T20:10Z doing→done — verify exit 0 @ 8567e57+1

## comments
- 2026-12-24T15:55Z [claude (a2ed396f-6365-47d5-ae2a-f025354c7f8a)] The director, 2026-12-24, on the verb's name (his words, this session's transcript): *"i am not so hot on 'program' as the name. off the cuff i'd prefer 'initiative' but would love other options. cluster? forest is a little too cheesy but the idea of a group of trees logically works for me. it's just a tree of trees. maybe some kind of thread/yarn metaphor? skein?"*
  
  Not a ruling: `program` is out of favour, `initiative` is his first lean, and he asked for options. The second half of the held question (whether the read marks the ready blockers `sequence.md` does not place) is unanswered. The task stays blocked on both.
- 2026-12-24T16:46Z [claude (a2ed396f-6365-47d5-ae2a-f025354c7f8a)] director, asked "The program read is ruled in as a verb. What is it called (portfolio program is the proposal's placeholder), and does it mark the ready blockers that sequence.md does not place? Recommended: portfolio program, and yes, one mark on the blocker's line, since the union pipeline already holds the overlay.": "On the name, of initiative, strand, skein and portfolio tree: "strand". On marking the ready blockers sequence.md does not place: "No mark"."
- 2026-12-24T20:10Z [claude (8e23e6da-d453-4d8e-8d89-7cfe26bfbdf1)] Built: `portfolio strand`, the verb over `src/strand.rs`. What this build decided, each in DESIGN §6's row or §9 and held by a test.
  
  - **A seed's spelling.** A root is positional, `<repo>#<id>`; a label is `--label <l>`, the flag `ready` and `prime` have, repeated for more. A root under a repo's former name is read under its present one, a bare id under the store whose alias is its prefix (`prime` prints bare ids), and a seed given twice counts once.
  - **A seed that names nothing refuses the read**, roots and labels both, by name, before a table prints. A root in a repo that is registered and not loaded says so with the skip reason. The model reports them as `Strand.missing`; the verb only refuses.
  - **Text.** `strand <seeds> — N tasks in S stores, L live`, then the four tables. Umbrellas and ready blockers are both capped at 20 with `… and N more (--json for the rest)`, since the listing cap is every listing's; a title is cut at 56 bytes. An umbrella says its state when it is not `open`. `--json` carries every member and row, `waits_on` as a list of `{repo, n}`.
  - **The statements' home for adopters** is a reference of its own, `references/strand.md`, on its own row of SKILL.md's map (the root's body is 8,176 of 8,192 bytes after it). Putting 3 KB of SQL in `asks.md` would have charged every session that files an ask. The reference's statements are DESIGN's block for block (`graph::strand_skill_publishes_designs_sql`), its sample is the verb's output on the test union line for line (`e2e::portfolio_strand`), and `e2e::portfolio_strand_tables_are_the_published_sql` runs each statement from the reference through `portfolio q --json` and holds its rows to the verb's, under three sets of seeds.
  
  Found on the way: `q --json` gave a string for every number that was not a 64-bit signed integer or float, so the blockers statement's `place` (from `row_number()`) came back `"3"` beside the verb's `3`. Filed and fixed as mw-3ah4ay5 (commit 546c28f).
  
  Measured:
  - On the real union, the portfolio's own question (root `portfolio#po-g4h4x6z` and labels `faces`, `f0`–`f5`): 405 tasks in 5 stores, 136 live; 35 lines, 2,898 bytes; `sequence.md` byte-identical before and after. The verb's JSON and the reference's five statements run through `portfolio q --json` gave equal rows: scope 405, size 12, umbrellas 18, ready blockers 7, asks 3.
  - Perf, release build, one run at load 51 to 65: `portfolio_strand_20_repos` 72 ms beside `portfolio_20_repos` 68 ms, the strand a root that needs every task of all twenty stores. `bench-baseline.json` has the row at 72 as observed. `portfolio_20_repos` read 68 against its baseline of 27 in that run, so the new row is high by about that ratio and its 1.5x wall is loose until the measurement mw-3hdpsc4 proposes reseeds it.
  - Eleven deliberate breaks, each caught by the test meant for it: prune on read; the title cut at 57; the skip reason dropped; `place` swapped for `queued` in the JSON; the cap at 21; a label on no task let through; a root no store holds let through; bare-id resolution off; the former repo name not resolved; duplicate seeds kept; the unit tests' plural and umbrella state.
  
  What an adopter needs to hear at the next release, in a sentence: `portfolio strand <repo>#<id>… --label <l>` answers where work that crosses repos stands in one read (what is left in which store, which umbrellas are open, which ready task the rest waits on), and `q --json` now returns every number as a number. No notes file is drafted: a release and its notes are the director's call.
  
  Not touched: `README.md` and `docs/portfolios.md`, which walk the portfolio verbs in the director's voice and do not name this one.
