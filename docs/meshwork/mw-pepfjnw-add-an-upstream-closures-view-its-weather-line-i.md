---
id: mw-pepfjnw
title: "Add an upstream-closures view, its weather line in prime, and a stored bookmark for where the last look ended"
category: core/portfolio
seq: 590
verify: run cargo test upstream_closures_view_and_bookmark
docs:
  - docs/CASE-STUDY-sessions-on-0.5.md#65-things-sql-showed-are-missing-verb--view
  - docs/CASE-STUDY-sessions-on-0.5.md#5-sql-in-the-wild
status: open
created: 2026-11-13T20:19Z
parent: mw-1z01ga4
handoff: |
  Nothing is written for this one yet: no test, no code. It is held on a
  question for the owner — where the bookmark lives and what moves it
  —
  because the body says a new verb or flag to move it needs his word. The
  session that wrote this put the question in its closing message and
  left before an answer; `prime` leads with it, and
  `reopen mw-pepfjnw --answer "<his words>"` records his reply and
  releases the task. The two shapes offered him, neither built: a key in
  config.toml that a flag on an existing verb moves, or a line in the
  per-clone `.cache/` beside the session ledger that the read itself
  moves. The first is shared through git and is new surface; the second
  is per clone, is lost with the cache, and asks for none.
  
  What the three sessions before this one established, which this task
  can stand on:
  
  - A view is a body in `scripts/mine_views.py`; `FORMAT-views.sql` is
  that
  script's `--sql` output, redirected, never edited. `VIEWS` in
  `src/views.rs` is the list of contract names and says thirteen, in its
  doc, in FORMAT.md §Views (line 162), in the header `mine_views.py`
  writes and in DESIGN line 92; a fourteenth moves all of them, and
  `views::tests::published_sql_is_thirteen_views_plus_helpers` by name.
  `tests/suite/conformance.rs` holds the list the goldens are written
  from; `MESHWORK_BLESS=1 cargo test --test suite --
  conformance::views_golden` re-blesses, and the diff is read.
  - The view needs other repos' tasks and their logs. A local session
  holds only this store's `log`: `tables::session_for` injects a foreign
  `needs` target as a row when it is terminal and never its log lines
  (`log_batch` takes `stores` alone). So in `q` the view sees nothing
  upstream; in `portfolio q` it sees everything. Decide which session
  the weather line reads before writing it. `prime` already makes one
  union read for the inbox (`crate::addressed::union()`), and MW-S15
  says its scope widens by nothing beyond that read.
  - `prime`'s weather is `weather_lines` in `src/cli/prime_render.rs`, and
  the digest is held to 6,144 bytes by gate §8; it measures 5,040 on this
  store.
  - The wording is the risk the body names. The query is in the case study
  §5, lines 352 to 358; the wrapper script's output read as an order to
  consume the whole list.
  
  `ready_since` landed two tasks ago and is the nearest model for a
  column, a Rust twin and a differential test: `src/ready_since.rs`,
  `graph::ready_since_column_rust_matches_view`.
  
  Rules this session paid for:
  - clippy holds every function to 100 lines, tests included, and the
  suite carries no `allow`. `similar_names` fires on `cited` beside
  `citer`.
  - A new model module goes in `MODEL_MODULES` in `tests/suite/arch.rs`.
  - A test that reads a NULL from `q --json` gets JSON `null`, not `""`.
  - A golden that holds a day count needs `MESHWORK_TODAY` in its test.
  - Deliberate breaks: `mutate_run.py` in the session scratchpad took a
  JSON table of `[name, file, old, new]` and ran the named tests once
  per row, restoring the file after each. It is gone with the
  scratchpad; a short script rebuilds it.
  - Run the gate in the background as `./verify_meshwork.sh > log 2>&1;
  echo "gate exit=$?" >> log`, and edit no source file while it runs.
  - Gate §7 failed once here with every median doubled, `prime_1k` at 110
  ms against 38 an hour before, on benchmarks the change never touched.
  `uptime` read a load of 32: another session was compiling in a sibling
  repo. The same tree passed when the 1-minute load was under 8. Check
  `uptime` and `pgrep -fl rustc` before reading a perf failure as the
  code's.
blocked-reason:
---
One repo that consumes its siblings' output wrote the same query in 35 of the 46 SQL-rich sessions
read: which tasks did the repos I depend on close since I last looked, that nothing of mine links
to? It is the task graph used as a change feed. Over six weeks the idiom grew a wrapper script, a
session-start hook and a place inside `verify:`, and each session re-derives the previous window's
end from `log`, because nothing stores it. The finding rests on that one repo.

The owner asked for this task on 2026-11-13 — "also add tasks for the items in section 6.5 and
6.6".

Done:

- A view: tasks closed in registered repos within the window, with no edge to or from this store.
  It is a fourteenth view, so FORMAT.md §Views, `FORMAT-views.sql`, `q --help` and the conformance
  corpus carry it.
- One weather line in `prime`: a count and the window. The wording is the risk — the homegrown
  version's output read to the agent as an order to consume the whole list at once. The line
  reports, and names no list to clear.
- A stored bookmark for where the last look ended, so the window's start is read and not
  re-derived. Where it lives and what moves it are written into DESIGN before the test; FORMAT.md
  gains the field. A new verb or flag to move it is surface on a frozen CLI and needs the owner's
  word in the session that designs it.

## log
- 2026-11-13T20:19Z created
- 2026-11-18T16:03Z handoff by claude (1aaed363-3a05-4df7-947d-daab14eeb455)
- 2026-11-18T16:04Z open→blocked — a question for the owner: Where does the upstream-closures bookmark live, and what moves it? (a) a key in config.toml, shared through git, moved by a new flag on an existing verb: new surface on the frozen CLI. (b) a line in the per-clone .cache/, moved by the read itself: no new surface, per clone, lost with the cache.
- 2026-11-18T16:04Z handoff by claude (1aaed363-3a05-4df7-947d-daab14eeb455)
- 2026-11-18T16:44Z blocked→open — owner answered

## comments
- 2026-11-18T16:44Z [claude (6b560f76-947b-4b82-ac4c-acbe984542bb)] owner, asked "Where does the upstream-closures bookmark live, and what moves it? (a) a key in config.toml, shared through git, moved by a new flag on an existing verb: new surface on the frozen CLI. (b) a line in the per-clone .cache/, moved by the read itself: no new surface, per clone, lost with the cache.": "(b) .cache/ line, moved by the read"
- 2026-11-18T16:45Z [claude (6b560f76-947b-4b82-ac4c-acbe984542bb)] The owner, in this session, 2026-11-18, picked from the two shapes put to him in a dialog: "(b) .cache/ line, moved by the read". As shown to him: a line in the per-clone, gitignored docs/meshwork/.cache/, beside session-ledger, moved by the read itself; no new CLI surface; per clone, lost with the cache; looking at the list is what advances the window. Nothing is built yet.
