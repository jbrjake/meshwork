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
handoff: |
  Nothing is written for this one yet: no test, no code. Read from the
  code,
  not built.
  
  The grammar is `src/verify_dsl.rs`: `Predicate` is the enum,
  `predicate()`
  parses one, `classify()` splits `all(…)` on commas, `KEYWORDS` decides
  whether text is keyword-led at all, and `GRAMMAR_HELP` and
  `GRAMMAR_LINE`
  are the help text `verify --help`, `close --help` and every refusal
  print.
  `children done` is two words with no path, so it is the first predicate
  `one_path` does not serve.
  
  The executor is `src/verify_exec.rs::execute(root, preds)`. It is handed
  a
  repo root and nothing about the task, and this arm needs the task: its
  id,
  and the status of everything that names it as `parent:`. Three callers
  pass through it or beside it and each needs the same answer:
  `src/cli/close.rs::routed_verdict` (close, and the `verify` verb),
  `src/cli/red_check.rs` (`start`'s red-check) and `src/lint_verify.rs`
  (what lint says about a verify). `src/cli/add.rs:367` classifies at
  authoring time and needs only the parse.
  
  The body's rules, which the test should hold one by one: passes when no
  child is live; a task that has never had a child is refused, not passed,
  the way `lacks` refuses a missing file; a refused close prints the live
  children as id, status, title; no shell and no approval gate, so
  `routed_verdict` must not send it to `gate_run` or `require_trusted`.
  
  `start` red-checks a verify and calls one that is already green blind to
  the work. An umbrella with every child closed is green by design; see
  how
  `red_check.rs` words that before deciding what `start` says here.
  
  The store's live umbrellas carry the legacy-shell shape,
  `docs/meshwork/meshwork q "SELECT live_children FROM graph WHERE id =
  '<id>'" --json | grep -q '"rows":\[\[0\]\]'`: mw-1z01ga4 is one. The
  body
  asks for them to be recast with `set <id> --verify 'children done'` in
  the
  same commit, and `references/verifies.md` §Shapes teaches the old shape
  at
  its line 18.
  
  SKILL.md's grammar block gains a line; the body is 7,478 bytes of 8,192.
  
  Rules the last two tasks paid for:
  - clippy holds every function to 100 lines, tests included, with no
  `allow` in the suite; `similar_names` fires on `cited` beside `citer`.
  - A new model module goes in `MODEL_MODULES` in `tests/suite/arch.rs`.
  - A `ready` row now ends `(ready Nd)` once it is a day old; a test that
  asserts a whole `ready` line on a pinned clock sees it.
  - Run the gate in the background as `./verify_meshwork.sh > log 2>&1;
  echo "gate exit=$?" >> log`, and edit no source file while it runs.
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
