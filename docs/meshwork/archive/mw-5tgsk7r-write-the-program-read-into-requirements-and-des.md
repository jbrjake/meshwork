---
id: mw-5tgsk7r
title: "Write the strand read into REQUIREMENTS and DESIGN as the director ruled it, and move the proposal to the archive"
status: done
category: core/graph
parent: mw-nybkmst
discovered-from: mw-kjpm691
verify: "all(exists docs/archive/PROPOSAL-program-read.md, absent docs/pending/PROPOSAL-program-read.md, contains docs/REQUIREMENTS-meshwork.md /Scope ruling \\(director 2026-12-24\\)/)"
docs:
  - docs/archive/PROPOSAL-program-read.md
seq: 61
created: 2026-12-24T15:21Z
---

The director, 2026-12-24, on docs/pending/PROPOSAL-program-read.md: *"go for it, program read
as verb. both as seeds. but document the sql it uses."* (recorded on mw-nybkmst.)

Ruled: the read is in scope, as a verb; its seeds are root tasks and labels, both. Read from
"go for it" as taking the proposal's recommendation, which is this session's reading and not
his words: the one rule for reaching (the seeds, everything under a member by `parent`, and
every live task a member needs, in any store), with no flag to widen it.

Not ruled, and put to him: the verb's name (`portfolio program` is the proposal's
placeholder) and whether the read marks the blockers `sequence.md` does not place.

"Document the sql it uses" is read here as the house pattern for a number computed in Rust:
the scope and each table have a published SQL statement, the Rust is held equal to it by a
test, and a session can read and adapt the statement. `scripts/program/recipe.py` holds a
clause that runs today and recurses with `UNION`.

This task writes the ruling down and builds nothing: the scope ruling in REQUIREMENTS §3 with
his words, the requirement the verb answers, DESIGN §9's paragraph for it with the SQL, and
the proposal moved to `docs/archive/` with its lines in both indexes. DESIGN §6's row lands
with the verb, since the surface test reads that table against the binary.

## log
- 2026-12-24T15:21Z created
- 2026-12-24T16:48Z open→doing — claimed by claude (a2ed396f-6365-47d5-ae2a-f025354c7f8a)
- 2026-12-24T17:56Z doing→open
- 2026-12-24T18:06Z open→done — verify exit 0 @ ecfcc5c+2
