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
