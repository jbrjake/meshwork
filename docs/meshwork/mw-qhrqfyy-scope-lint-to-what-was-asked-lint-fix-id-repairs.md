---
id: mw-qhrqfyy
title: "Scope lint to what was asked — lint --fix <id> repairs one task, and lint can report only the tasks this session touched"
category: core/hygiene
seq: 560
verify: "all(run cargo test lint_fix_scoped_to_one_id, run cargo test lint_scoped_to_session_touched)"
docs:
  - docs/CASE-STUDY-sessions-on-0.5.md#65-things-sql-showed-are-missing-verb--view
  - docs/CASE-STUDY-sessions-on-0.5.md#39-mechanics--small-frequent-cheap-to-fix
status: open
created: 2026-11-13T20:19Z
parent: mw-1z01ga4
handoff: |
  Nothing is written for this one yet: no test, no code.
  
  Two pieces of new surface, both named in the body: a positional on `lint
  --fix` and a `--session` flag. The owner asked for the task on
  2026-11-13 and has been asked nothing else about it. If the flag's name
  or what "touched" means reads as his call once you design it, put it to
  him in the session; if he is not there, `block mw-qhrqfyy --owner
  "<question>"` holds it and `prime` leads with it.
  
  Where it goes. `lint` is `src/cli/lint.rs`, 662 lines of 750, so the
  first move is a split: the `fix_*` repairs want a file of their own
  before anything is added. `run` applies every repair over the whole
  store and then `fix_compact` bundles the archive; a scoped `--fix <id>`
  applies only what touches that task's file, never calls `fix_compact`,
  and reports what it left alone elsewhere. For "the tasks this session
  touched" there are two sources and neither is complete:
  `.cache/session-ledger` (`src/cli/session.rs`) records only `add` and
  `close` under the session author, and the task files carry that author
  on `claimed by`, `handoff by` and comment lines but not on `set` or
  `block`. Decide which reading is "touched" before the test. The summary
  line still counts the whole store.
  
  The skill changed shape this session. SKILL.md is the rules, the loop
  and a map, 7,328 of 8,192 bytes, and what the root teaches is measured:
  `scripts/survey/verbs.py` gives the share of sessions using each verb,
  and the verbs past half are a list in `tests/suite/arch_skill.rs`.
  `lint` is on it at 77%, so it is in the root's End step. Its two new
  flags have no usage yet: they go in `references/lint.md`, with at most a
  few words in that step if `--session` turns out to be how the step is
  run.
  
  Rules this session paid for:
  - `cargo clippy --all-targets -- -D warnings` before the gate. It fired
  on `similar_names` (`held` beside `head` in a test) and on
  `ends_with(".md")`.
  - Run the gate in the background as `./verify_meshwork.sh > log 2>&1;
  echo "gate exit=$?" >> log` and read the `gate exit=` line.
  - A new `tasks` column or JSON key moves goldens: `MESHWORK_BLESS=1
  cargo test --test suite -- format::conformance_corpus
  tree_why_blocked_golden`, then read the diff. `e2e_query_names.rs` pins
  the column list in two places.
  - A `batch_edit.py` spec is written with the Write tool, then `python3
  ../scripts/batch_edit.py <spec>`.
  - New surface on the frozen CLI has taken a REQUIREMENTS line and a
  TRACE row each time: MW-M5, MW-M6.
  - `tests/suite/lint.rs` is at 735 of 750. A new lint test is a
  part-file; `lint_owner_gate.rs` is the model.
  - `src/cli/transition.rs` is at 556; `start`'s red-check moved out to
  `src/cli/red_check.rs` to keep it there.
  
  Left for the owner, said to him at the end of the session that wrote
  this: the bookmark of the upstream-closures task (where it lives, what
  moves it) is his word in the session that designs it, and the README
  says nothing yet of `block --owner` or `reopen --answer`.
---
`lint --fix`, run to repair one file, bundled the archive and rewrote fifteen unrelated tasks.
And `lint`'s tail in a long-lived store is hundreds of standing warnings, so the one row a session
caused is easy to miss.

The owner asked for this task on 2026-11-13 — "also add tasks for the items in section 6.5 and
6.6". The positional and the flag are new surface on a frozen CLI.

Done:

- `lint --fix <id>` applies only the repairs that touch that task's file, and reports what it left
  unrepaired elsewhere. Bare `lint --fix` behaves as now.
- `lint --session` reports only the tasks the session author touched; its summary line still
  counts the whole store. DESIGN §6 fixes the flag's name.
- DESIGN §6, the `e2e::cli_surface_frozen` golden and the SKILL.md `lint` line land in the same
  commit.

## log
- 2026-11-13T20:19Z created
- 2026-11-18T14:45Z handoff by claude (844bd93a-75f0-4945-841e-31a50a677ea3)
- 2026-11-18T14:45Z handoff by claude (844bd93a-75f0-4945-841e-31a50a677ea3)
- 2026-11-18T14:59Z handoff by claude (844bd93a-75f0-4945-841e-31a50a677ea3)
