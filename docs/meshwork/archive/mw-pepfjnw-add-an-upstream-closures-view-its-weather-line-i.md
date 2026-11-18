---
id: mw-pepfjnw
title: "Add an upstream-closures view, its weather line in prime, and a stored bookmark for where the last look ended"
category: core/portfolio
seq: 590
verify: run cargo test upstream_closures_view_and_bookmark
docs:
  - docs/CASE-STUDY-sessions-on-0.5.md#65-things-sql-showed-are-missing-verb--view
  - docs/CASE-STUDY-sessions-on-0.5.md#5-sql-in-the-wild
status: done
created: 2026-11-13T20:19Z
parent: mw-1z01ga4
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
- 2026-11-18T16:55Z open→doing — claimed by claude (6b560f76-947b-4b82-ac4c-acbe984542bb)
- 2026-11-18T17:12Z doing→done — verify exit 0 @ 802453f+38

## comments
- 2026-11-18T16:44Z [claude (6b560f76-947b-4b82-ac4c-acbe984542bb)] owner, asked "Where does the upstream-closures bookmark live, and what moves it? (a) a key in config.toml, shared through git, moved by a new flag on an existing verb: new surface on the frozen CLI. (b) a line in the per-clone .cache/, moved by the read itself: no new surface, per clone, lost with the cache.": "(b) .cache/ line, moved by the read"
- 2026-11-18T16:45Z [claude (6b560f76-947b-4b82-ac4c-acbe984542bb)] The owner, in this session, 2026-11-18, picked from the two shapes put to him in a dialog: "(b) .cache/ line, moved by the read". As shown to him: a line in the per-clone, gitignored docs/meshwork/.cache/, beside session-ledger, moved by the read itself; no new CLI surface; per clone, lost with the cache; looking at the list is what advances the window. Nothing is built yet.
- 2026-11-18T17:12Z [claude (6b560f76-947b-4b82-ac4c-acbe984542bb)] **What landed.** The fourteenth view, `upstream`; one weather line in `prime`; the bookmark in the per-clone cache, moved by the read, as the owner picked.
  
  - **The view** (`scripts/mine_views.py`, `FORMAT-views.sql`, FORMAT.md §Views): a row per looking repo and task another loaded repo closed inside the window, with no edge of any kind between that task and any task of the looking repo, either way. Columns `repo`, `gid`, `up_repo`, `id`, `title`, `closed_at`, `closed`, `waited_on`. A single-repo `q` has no rows; `portfolio q` does.
  - **`waited_on`** is true where the looking repo's live work waits on the closing repo: a live task's cross-repo `needs`, or a live ask's addressee. The body says "tasks closed in registered repos", and the view lists all of them; the flag is what the weather line counts. Measured on the 14-repo portfolio on 2026-11-18 before choosing: every other registered repo's unlinked closures came to 65–97 a day in each repo, the waited-on repos' to 0–50, and 0 in the three repos that wait on nobody.
  - **`closed`** is the close as a minute stamp, text. It exists because the engine refuses `2026-11-18T12:00Z` as a timestamp literal: `closed_at >= '<the stamp prime prints>'` errors, `closed >= '…'` works. Found by running the skill's own sentence on the real portfolio.
  - **The line** (`src/cli/pulse.rs::upstream_line`, placed first under the pulse block): `- upstream since <stamp>: closed N with no edge here · <repo> n · …`, up to three repos, omitted at zero; `- upstream 7d: …` when no bookmark can be used. `prime --json` carries `data.upstream` (`since`, `bookmarked`, `closed`, `repos`), null with no registry.
  - **The bookmark** (`src/upstream.rs`): `docs/meshwork/.cache/upstream-seen`, one stamp, rewritten to `clock.now` by every `prime` that had a union to read. Absent, nonconforming, later than now or older than the window, it gives way to the window's lower bound, so the line's count is always a subset of the view's rows. With no registry nothing is read and nothing is written.
  - **The Rust twin** (`upstream::closures`) is what `prime` runs; `graph::upstream_rust_matches_view` holds it equal to the SQL over the linked fixture, which gained `right#rt-up00001` so the corpus holds a waited-on row. The re-blessed goldens changed by that one task and nothing else.
  
  **Proven.** Twelve deliberate breaks, one at a time, each caught by a named test: a linked closure counted, every repo waited on, the ask arm and the needs arm of `waited_on` each removed on each side, the window's lower bound removed on each side, any bookmark believed, a look ignoring the bookmark, the look not moving it. The `closed` assertions were watched failing before the view had the column.
  
  **On this store.** The first real look printed `- upstream 7d: closed 6 with no edge here · jbrubin-net 4 · portfolio 2` and wrote the bookmark; the next printed no line.
  
  **Not changed, and the owner's.** README.md:451 still says the derived layer is "thirteen views". It is fourteen.
- 2026-11-18T17:12Z [claude (6b560f76-947b-4b82-ac4c-acbe984542bb)] The full gate is green on this change over 802453f: ALL SECTIONS PASS, gate exit=0, 440 tests, §7 prime_1k median 37 ms, §8 prime 5979B of 6144B, §9 README replay clean. On the real 14-repo portfolio a release prime took 0.17 s before the change and 0.18 s after, seven runs each.
