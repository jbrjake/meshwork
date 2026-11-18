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
status: done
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
- 2026-11-18T15:47Z handoff by claude (1aaed363-3a05-4df7-947d-daab14eeb455)
- 2026-11-18T15:48Z open→doing — claimed by claude (1aaed363-3a05-4df7-947d-daab14eeb455)
- 2026-11-18T16:03Z doing→done — verify exit 0 @ 562d494+16

## comments
- 2026-11-18T16:03Z [claude (1aaed363-3a05-4df7-947d-daab14eeb455)] What landed, what was chosen, what was checked.
  
  Landed. `children done` is a predicate of the verify grammar, alone or inside `all(…)`: `Predicate::ChildrenDone` in `src/verify_dsl.rs`, evaluated in `src/verify_exec.rs`, which is now told which task the verify belongs to — `execute(root, id, preds)`. It holds when no task naming this one as `parent:` is live, and refuses a task nothing names. It spawns nothing, so `routed_verdict` sends it to no gate: `close` and `verify` run it with no trust granted. A close or a `verify` it refuses prints `live children of <id> (N of M):` and a row per child — id, status, title, twenty at most — above the refusal. `verify --help`, `close --help` and the one-line grammar every refusal carries name the arm. REQUIREMENTS has it as MW-N5; DESIGN §12b, TRACE, the SKILL.md grammar block and the umbrella shape in `references/verifies.md` carry it, and the golden-pinned grammar corpus has six new lines.
  
  This store had one live umbrella on the legacy-shell shape, mw-1z01ga4, the parent of this task. Its verify is `children done` now; `verify mw-1z01ga4` lists this task and mw-pepfjnw and refuses, and `verify-shell` names one task fewer.
  
  Chosen here, none of it put to the owner; each is his to reverse:
  
  1. The children are listed on lines of their own above the refusal, on stderr, and the refusal stays one line: `<id> stays open: verify failed — children done: 2 of 3 children live`. `verify` appends ` — nothing recorded` to whatever the executor says, and a list inside that string would end with it.
  2. The list is printed only when the verify carries the arm and a child is live. A parent on a file check gets no list, and neither does `all(children done, exists …)` once the children are done and the file is what is missing.
  3. A dropped child is not live, as in `graph.live_children`. An umbrella whose every child was dropped closes.
  4. Children are read from this store. A task in another repo naming this one as parent is not seen; the body did not ask for it.
  5. `start` on an umbrella whose children are all done says what it says of any verify already green: tighten it, or close if the work is done. Left as it is.
  
  Checked. Both tests were watched red on `unknown predicate: children` before the code existed. Nine deliberate breaks were run against them, one at a time, each restored after, and each turned a test red: a task nothing names passing, live children not holding the close, a dropped child counted live, every task counted a child, the list not printed, the list printed under any refused verify, any word after `children` parsing, `children` not a keyword, the help not naming the arm.
  
  The gate failed once before it passed. Section 7 read every perf median doubled — `prime_1k` 110 ms against a 100 ms budget, 38 an hour earlier — on benchmarks this change does not touch. The load average was 32: another session was compiling in `tensoon` and `sazed`. Nothing was changed; the gate was run again once the 1-minute load fell under 8 and passed whole, `prime_1k` at 38.
  
  For the owner: the README's verify grammar section does not name the arm. His to add or leave.
