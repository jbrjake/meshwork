---
id: mw-xhar6pz
title: Refuse children done over a child file that does not parse
parent: mw-sk392hz
category: core/verify
seq: 230
verify: run cargo test e2e::children_done_refuses_an_unreadable_child
docs:
  - docs/pending/REVIEW-v0.6.0.md#logic
status: open
created: 2026-12-06T16:49Z
handoff: | # 2026-12-07T15:51Z claude (9f65b7c0-fee7-4acd-9eec-0a1d06962d64)
  Fourteen logic findings of the v0.6.0 review are fixed; the last four,
  each on its own green gate and commit, are the union-merge fold (new
  keys are written ahead of the frontmatter's trailing blocks,
  `edit::new_key_at`), the duplicate-key repair (`src/dup_keys.rs`: a
  later occurrence goes with its lines, a second plain list's items join
  the first), prime's budget (the weather's doing and blocked rows are the
  last step of `pulse::fit`) and the stamped handoff key line (`handoff: |
  # <stamp> <author>`, so two clones' handoffs merge into a duplicate
  key). None is pushed. `tree mw-sk392hz` shows what is left; this task is
  the next of its siblings by seq.
  
  Nothing is written for this one: no test, no code. Its body is the
  reproduction.
  
  The README replay changed in this session too:
  `scripts/check_readme_transcripts.py` runs the canonical shim
  (`hooks/meshwork`) over the binary under test in one session with a
  fixed id, holds a pasted task file to the store's file line for line,
  and fails a README command that names an author by hand. A README line
  is copied from its output (`README_REPLAY_DUMP=<file>`), never typed.
  
  What this session's fixes left that later tasks can lean on:
  - `edit::block_end` is `pub(crate)`: the end of the lines a frontmatter
  key owns.
  - `edit::set_block` takes the note that goes after the block indicator.
  - `dup_keys::repair(text)` returns the repaired text and a `Dropped` per
  later occurrence; `Dropped::log_note` is its log entry.
  - `pulse::Cuts` has a row count per cut and a new step goes in `fit`'s
  `steps`; `pulse::weather_under` is where the weather's rows are cut.
  - A new model module goes in `MODEL_MODULES` in `tests/suite/arch.rs`,
  or `arch::model_boundary_list_is_complete` fails.
  - Tests that need prime to overflow: a long weather no longer reaches
  the truncation tail, it reaches the weather cut.
  
  In the tree, uncommitted, from sessions on 2026-12-02 and 2026-12-05,
  and left as found: docs/pending/SPIKE-prioritization-rubric.md (Appendix
  A), docs/pending/PROPOSAL-citation-pins.md, scripts/pins/,
  scripts/rubric/ and the archived task file of the citation-pins design,
  whose verify names docs/PROPOSAL-citation-pins.md where the file is
  under docs/pending/. Commit by explicit path so none of it rides along.
---
Finding 18, one reproduction. `src/verify_exec.rs:82-84` skips a child that is not `ParsedTask::Valid`, so an umbrella with one closed child and one live child whose frontmatter is broken verifies green. An unreadable child refuses by name, as a missing file does for `lacks`.

## log
- 2026-12-06T16:49Z created
- 2026-12-07T15:14Z handoff by claude (9f65b7c0-fee7-4acd-9eec-0a1d06962d64)
- 2026-12-07T15:14Z handoff by claude (9f65b7c0-fee7-4acd-9eec-0a1d06962d64)
- 2026-12-07T15:38Z handoff by claude (9f65b7c0-fee7-4acd-9eec-0a1d06962d64)
- 2026-12-07T15:51Z handoff by claude (9f65b7c0-fee7-4acd-9eec-0a1d06962d64)
