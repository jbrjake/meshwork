---
id: mw-qhrqfyy
title: "Scope lint to what was asked — lint --fix <id> repairs one task, and lint can report only the tasks this session touched"
category: core/hygiene
seq: 560
verify: "all(run cargo test lint_fix_scoped_to_one_id, run cargo test lint_scoped_to_session_touched)"
docs:
  - docs/CASE-STUDY-sessions-on-0.5.md#65-things-sql-showed-are-missing-verb--view
  - docs/CASE-STUDY-sessions-on-0.5.md#39-mechanics--small-frequent-cheap-to-fix
status: done
created: 2026-11-13T20:19Z
parent: mw-1z01ga4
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
- 2026-11-18T15:04Z open→doing — claimed by claude (1aaed363-3a05-4df7-947d-daab14eeb455)
- 2026-11-18T15:26Z doing→done — verify exit 0 @ 9f11f81+21

## comments
- 2026-11-18T15:26Z [claude (1aaed363-3a05-4df7-947d-daab14eeb455)] What landed, what was chosen, what was checked.
  
  Landed. `lint [--fix] [<id>] [--session] [--explain code]`. An id or `--session` is a scope: it narrows the rows printed and the files `--fix` writes, never the counts or the exit status, which stay the whole store's. `src/cli/lint.rs` was 662 lines of 750 and is 263: the repairs moved to `src/cli/lint_fix.rs` (544), where one `Pass` asks of each repair "is this file mine to write" and notes the id when it is not, and the scope is `src/cli/lint_scope.rs`. REQUIREMENTS has it as MW-M7, DESIGN §6 in the `lint` row, TRACE names the five tests, and the skill teaches it in the End step and in `references/lint.md`.
  
  Chosen here, none of it put to the owner. The body fixed the positional and the flag's name; these are what it left open, and each is his to reverse:
  
  1. "Touched" is every task the session author wrote to. The per-clone ledger noted only `add` and `close`; now every verb that changes a task's file appends a `wrote` line under `MESHWORK_AUTHOR` — `set`, `comment`, `attach`, `start`, `block`, `drop`, `reopen`, `dep add`/`rm`, `cover`, `import todo`, and the attempt line of a `close` the verify refused. The hook is one match in `cli::written_task` with no wildcard arm, so a new verb is placed before it compiles. The other reading — the author strings task files already carry — misses `set` and `block`, and was not taken. The tally `add` and `close` print reads `filed` and `closed` lines only and is unmoved.
  2. A scoped report carries the findings on the tasks in scope and the findings that name one as a whole id. Closing a task makes another task's handoff cite a closed one; that row sits on the other task, and a subject-only scope would hide the one row the session caused.
  3. `lint <id>` with no `--fix` is that task's report and writes nothing. The alternative was to refuse the id without `--fix`, which answers a read with advice to run a write.
  4. `--fix --session` repairs the session's tasks only: a scope applies to rows and repairs alike, whichever way it is spelled.
  5. A scoped `--fix` never makes the store's own repairs — `.gitattributes`, the shim, duplicate ids (the re-slug rewrites every referencer), archive bundling — and names each one that had work to do on the `left unrepaired elsewhere` line, beside the other tasks it passed over. The line names eight and counts the rest.
  6. Nothing folds under a scope: its rows are few, and `verify-shell` on a task the session wrote is the session's to see.
  7. `--session` with no `MESHWORK_AUTHOR` is refused, naming the variable and the shim. `<id>` with `--session` is a usage error.
  8. A scoped call that fails on an error outside its rows says so: `N lint error(s), K outside what was asked — \`lint\` lists them`. Without it the call exits 1 under a report that shows no error.
  9. The skill's End step still says `lint`, the verb 77% of sessions run, and adds that `lint --session` reports only the tasks you wrote to and that `lint --fix <id>` mends one task. The rest is in `references/lint.md`. SKILL.md's body is 7,478 bytes of 8,192.
  
  Checked. The two tests the verify names were watched red before the code existed, then recut into five to stay under clippy's hundred lines a function. Ten deliberate breaks were run against the five, one at a time, each restored after, and each turned a test red: a fix that ignores the scope; a scoped fix that bundles the archive; one that restores `.gitattributes`; a report that ignores the scope; a scope that matches a finding's subject alone; the dispatch hook removed; the refused-close note removed; the import note removed; another session's writes counted; the errors-elsewhere message dropped. The subject-alone break is caught only by the handoff case: `seq-collision` puts whichever id sorts first in the subject, so on random ids that assertion alone is a coin flip.
  
  For the owner: the README's `lint` paragraph says nothing of a scope. His to add or leave.
