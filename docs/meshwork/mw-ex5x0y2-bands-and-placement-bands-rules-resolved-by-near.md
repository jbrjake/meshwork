---
id: mw-ex5x0y2
title: Bands and placement — [bands] rules resolved by nearest ancestor, the composite key, placed_by in the projection
category: capability/rank
needs: [mw-zwgp6x7, mw-ryd25rq, mw-v4d2hwt]
seq: 600
verify: run cargo test e2e::ready_bands_placement
docs:
  - docs/pending/PROPOSAL-prioritization.md#§-4-the-shape
  - docs/pending/PROPOSAL-prioritization.md#§-6-surfaces
  - FORMAT.md#§-config-toml
status: blocked
created: 2026-09-07T16:32Z
handoff: |
  Nothing is written for this one yet: no test, no code. It is next by
  rank now that the case-study umbrella is closed. Read
  `docs/PROPOSAL-prioritization.md` §4 and §6 before anything; this
  brief is only what the sessions before it paid for.
  
  Where a config key and a projection column were last added, as models:
  - `[decay] triage_days` and `[stats] window_days` are the config keys
  read today (`src/store.rs`, `Config::window_days`); `[bands]` is a third
  table beside them, and FORMAT.md §config.toml gains it.
  - A column with a Rust twin and a differential test:
  `src/ready_since.rs` with `graph::ready_since_column_rust_matches_view`,
  and `src/upstream.rs` with `graph::upstream_rust_matches_view`. `ready`
  and `prime` never register the views, so anything they print is computed
  in Rust and held equal to the SQL.
  - A view body is edited in `scripts/mine_views.py`; `FORMAT-views.sql`
  is `python3 scripts/mine_views.py --sql > FORMAT-views.sql`, never
  edited. `MESHWORK_BLESS=1 cargo test --test suite --
  conformance::views_golden` re-blesses, and the diff is read row by row.
  - `category_matches` in `src/tables.rs` is the whole-segment prefix rule
  the body names.
  
  Rules these sessions paid for:
  - clippy holds every function to 100 lines, tests included, and the
  suite carries no `allow`. `cli::prime::run` sits at 99: a line added
  there needs one moved out. `push_str(&format!(…))` is refused; build
  the string in one `format!` or a fold.
  - The e2e part-files are `include!`d into one module, so a helper's name
  is global: prefix it with the file's topic.
  - A new model module goes in `MODEL_MODULES` in `tests/suite/arch.rs`.
  `ParsedTask::Valid` holds a `Box<Task>`.
  - Run every sentence the skill teaches, verbatim, before committing it.
  The engine refuses a minute stamp (`2026-11-18T12:00Z`) as a timestamp
  literal; text columns in the stamp's own form compare fine.
  - A test that passes on its first run proves little. Break the code one
  line at a time and watch a named test fail: a short script taking a JSON
  table of `[name, file, old, new]`, running the filter once per row and
  restoring the file, does twelve in about ten minutes. It rebuilds
  `target/debug/meshwork` broken, so `cargo build` before the shim is used
  again.
  - `portfolio q`, `portfolio stats` and `portfolio search` are pure
  reads; `portfolio ready`, `next` and `seq` prune `sequence.md`.
  - Run the gate in the background as `./verify_meshwork.sh > log 2>&1;
  echo "gate exit=$?" >> log`, and edit no source file while it runs. A
  §7 failure with every median doubled is another session compiling:
  check `uptime` and `pgrep -fl rustc`, and run the whole gate again when
  the load is under 8.
  - The README is the owner's. A change to it is drafted in the tree, left
  uncommitted with its patch attached to the task, and committed on his
  word.
blocked-reason: a question for the director
director-question: "Bands were rejected on 2026-09-20. Which rubric replaces them? docs/pending/SPIKE-prioritization-rubric.md proposes one, and it was walked through with the director on 2026-12-02. This task, mw-3qvv4ar and mw-2dp07vg are rewritten to that ruling before any build."
---
`[bands]` in `config.toml`: category-prefix → band, `default`, one-line `reason`, resolved by
whole-segment nearest ancestor (`category_matches`). `place(t)` = `seq` else band else
`default`; the key `(overlay, place, -unlock, created, id)` with `-unlock` entering only when
`[bands]` exists (MW-R2's byte-identical promise otherwise — a golden test on every fixture
store). `placed_by` (`seq` | `band:<rule>` | `floor`) in the tasks projection and `placement`
in every ordering verb's `--json` (schema bump). FORMAT.md rows. MW-R1–R3.

## log
- 2026-09-07T16:32Z created
- 2026-11-18T17:13Z handoff by claude (6b560f76-947b-4b82-ac4c-acbe984542bb)
- 2026-12-02T15:39Z open→blocked — a question for the owner: Bands were rejected on 2026-09-20. Which rubric replaces them? docs/SPIKE-prioritization-rubric.md proposes one, and it was walked through with the owner on 2026-12-02. This task, mw-3qvv4ar and mw-2dp07vg are rewritten to that ruling before any build.
- 2026-12-05T18:59Z question for the director replaced — Bands were rejected on 2026-09-20. Which rubric replaces them? docs/archive/SPIKE-prioritization-rubric.md proposes one, and it was walked through with the director on 2026-12-02. This task, mw-3qvv4ar and mw-2dp07vg are rewritten to that ruling before any build.
- 2026-12-05T19:20Z question for the director replaced — Bands were rejected on 2026-09-20. Which rubric replaces them? docs/pending/SPIKE-prioritization-rubric.md proposes one, and it was walked through with the director on 2026-12-02. This task, mw-3qvv4ar and mw-2dp07vg are rewritten to that ruling before any build.

## comments
- 2026-12-24T21:54Z [claude (b60e2743-92ec-40cb-99d4-ca02871042b3)] Put to the director in session on 2026-12-24 with the spike's proposal and his words of 2026-12-02. His reply: "i'm not answering right now", and of this question and the one on mw-jzga8yj, "leave them." The question stays held as it is.
