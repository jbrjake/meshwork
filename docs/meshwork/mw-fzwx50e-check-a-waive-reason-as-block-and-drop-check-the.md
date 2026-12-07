---
id: mw-fzwx50e
title: Check a waive reason as block and drop check theirs
parent: mw-sk392hz
category: core/lifecycle
seq: 170
verify: run cargo test e2e::waive_reason_is_checked
docs:
  - docs/pending/REVIEW-v0.6.0.md#logic
status: open
created: 2026-12-06T16:49Z
handoff: |
  Six logic findings of the v0.6.0 review are fixed, each on its own green
  gate and commit (7efec2b, 7c91168, 16c9b56, d4c9390, f596520, 191ea8e);
  none is pushed. `tree` on this task's grandparent shows what is left.
  This
  task is the next of its siblings by seq that is ready; the two ahead of
  it
  are blocked, and prime carries why.
  
  What the fixes left that later tasks can lean on:
  - `src/cycle.rs`: `closing(edges, from, to)` returns the loop a new edge
  would close; `needs_edges` and `parent_edges` build the maps from a
  loaded store. `dep add`, `set --parent` and `add --batch` call it.
  - `store::find_in_dir` resolves by `parse::id_from_filename`, the whole
  id; a prefix is no longer a match anywhere.
  - `edit::set_scalar` now goes through `replace_block`, so every scalar
  writer takes a block value whole. The sibling fix for lint --fix on a
  duplicated block key can use `block_end` the same way.
  - `hooks/session-start.sh`: `runs()` is the one test of a binary, and a
  failed move or a binary that does not run leaves through `why` like a
  failed download.
  - tests: `tests/suite/e2e_cycles.rs` holds `hand_write_needs`,
  `hand_write_parent` and `CYCLE_BOUND` for stores a merge damaged;
  `tests/suite/e2e_id_resolution.rs` snapshots the store around refused
  verbs.
  
  Two traps met on the way: a new `src/*.rs` must be added to
  `MODEL_MODULES` in `tests/suite/arch.rs` or gate section 3 fails; and a
  background gate run must end on the gate itself, never a trailing
  `echo`,
  or the notification reports the echo's exit 0.
  
  For this task: `src/cli/close.rs` takes the waive reason with only the
  `<…>` placeholder check; `block --reason` and `drop --reason` are the
  model for what to refuse (a newline, an empty reason).
---
Finding 14. `src/cli/close.rs:209-223` refuses only a `<…>` placeholder. A reason with a newline archives a file that no longer parses (`reopen` refuses it, `lint --fix` cannot mend it) and writes a date-first line into the log; an empty reason is taken and recorded as `waived: ""`. `block` and `drop` call `reject_controls`.

## log
- 2026-12-06T16:49Z created
- 2026-12-07T03:28Z handoff by claude (ae66bf90-bff6-4526-9bdc-0c6d0a8b22ac)
- 2026-12-07T03:28Z handoff by claude (ae66bf90-bff6-4526-9bdc-0c6d0a8b22ac)
