---
id: mw-cpa7hzt
title: "Take the task-id citations out of FORMAT.md, DESIGN, REQUIREMENTS, TRACE and the build plan"
parent: mw-zg81nwf
category: meta/docs
seq: 44
verify: "all(lacks FORMAT.md /mw-[0-9a-z]{4}/, lacks docs/REQUIREMENTS-meshwork.md /mw-[0-9a-z]{4}/, lacks docs/DESIGN-meshwork.md /mw-[0-9a-z]{4,7}\\)/)"
docs:
  - FORMAT.md
status: done
created: 2026-12-05T18:57Z
---
The director, 2026-12-05: the cleanup was to deal with "referencing meshwork
tasks in places they shouldn't be".

A task id in a document's prose is a provenance note: it says which task
decided or built the thing, and a reader of the document cannot open it. Git
blame, the commit and the store carry that. FORMAT.md has 28, the design 207,
the requirements 32, the trace 6 and the build plan 3. An id stays only where
it is an operand: an example call or its output, or a pointer to live work
the text sends the reader to. Where an id stands in for a name ("the mw-k7r5
error"), the sentence names the thing.

## log
- 2026-12-05T18:57Z created
- 2026-12-05T19:01Z open→doing — claimed by claude (f336fb25-621f-44d2-9915-49904302cd1d)
- 2026-12-05T19:09Z doing→done — verify exit 0 @ 13c7fca+61

## comments
- 2026-12-05T19:09Z [claude (f336fb25-621f-44d2-9915-49904302cd1d)] Three ids stay in docs/PLAN-meshwork-build.md's Position line: they name the live tasks that hold the parked v1 acceptance and the deferred mirror items, so they are pointers to live work and no provenance. FORMAT.md, DESIGN, REQUIREMENTS and TRACE carry none.
