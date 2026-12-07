---
id: mw-0dfe59x
title: "Write the design for citation pins — a docs: link that names a clause pins itself, cover stays the claim; the evidence, the keep cost and the rulings it needs, unscheduled"
status: done
category: capability/spec
verify: "all(exists docs/PROPOSAL-citation-pins.md, contains docs/PROPOSAL-citation-pins.md /Rulings this needs/, exists scripts/pins/README.md)"
docs:
  - docs/PROPOSAL-spec-traceability.md#§-the-shape
  - FORMAT.md#§-clause-pins
seq: 780
created: 2026-12-05T16:14Z
---

Director, 2026-12-05: "i like the concept and the mechanics of it, but i feel like 'cover' is
too specific. we should be able to pin tasks that don't _implement_ a spec, but just rely on it
some way. more like 'cite' than 'cover'."; "does it make sense to just extend spec pinning to
all links to other documents, pinning whenever the slug line format appears in the path? so a
user/agent doesn't need to explicitly call 'cover', if they reference a doc with a slug, they'll
get pinning for free."; "there aren't many uses in the field because it's not very discoverable,
that's part of what i'm trying to fix with this idea"; then: "put together a design doc on this,
but we're not going to move forward right now."

The deliverable is the document and the scripts its numbers come from. Nothing is built, no
implementation task is filed, no format or CLI surface changes.

- `docs/PROPOSAL-citation-pins.md`: what exists, what the stores and transcripts show, the
  design (a `docs:` link that names a clause pins itself; where the hash lives; when it is
  minted; what `cover` and `spec audit` mean beside it; what keeping pins costs and what that
  needs), what it breaks, the alternatives weighed, and the rulings it needs from the director.
- `scripts/pins/`: the read-only surveys and scratch probes behind every number, with a README
  that is the method.

Two defects found on the way are written into the document and filed nowhere: pin resolution
re-reads its document once per pin, and a repin that changes nothing still writes a log line.

## log
- 2026-12-05T16:14Z created
- 2026-12-05T16:15Z open→doing — claimed by claude (3e6212a6-304f-4010-b95e-c990c6905211)
- 2026-12-05T16:24Z doing→done — verify exit 0 @ 1344970+18
