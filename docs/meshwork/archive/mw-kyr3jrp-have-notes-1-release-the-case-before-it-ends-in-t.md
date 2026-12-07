---
id: mw-kyr3jrp
title: "Have notes-1 release the case before it ends in the full demo's story, and notes-2 take it up"
status: done
category: demo/notes
answers: jbrubin-net#jb-hgakk2a
verify: "all(contains docs/archive/PLAN-demo-notes.md /meshwork reopen \\$CASE/, lacks docs/archive/PLAN-demo-notes.md /claimed: claude .notes-1./)"
docs:
  - CLAUDE.md#the-rest-of-the-tree
seq: 5
created: 2026-12-07T19:54Z
---

Answers jbrubin-net#jb-hgakk2a. In meshwork-demo-notes-portfolio's story, notes-1 ends with the case ("Stop edits made after a sync losing to older ones") in doing, so v0.6.0's prime tells notes-2 to leave a task it then works to its close. The release teaches the other half: a session releases what it still holds with reopen before it wraps up. notes-1 does that before its handoff; notes-2 starts the case when it takes the answer. The story's script is docs/archive/PLAN-demo-notes.md here; the replay is story/replay.sh in the demo repo.

## log
- 2026-12-07T19:54Z created
- 2026-12-07T19:54Z open→doing — claimed by claude (b06621e2-549b-4bb4-a808-b51e36e0360d)
- 2026-12-07T19:55Z doing→done — verify exit 0 @ 6e4dfbd+21

## comments
- 2026-12-07T19:55Z [claude (b06621e2-549b-4bb4-a808-b51e36e0360d)] Answered in meshwork-demo-notes-portfolio at 9452635, a local commit that is not pushed: `scripts/demo-full.sh` and anything else that clones the demo from GitHub still plays bc50353 until it is.
  
  What the story does now, in `story/replay.sh`:
  - notes-1 runs `meshwork reopen <case>` before its handoff, and the case goes `doing→open`. The say line above it: the case cannot close until the library answers, so notes-1 releases it before it stops.
  - notes-2's `prime` shows no `doing` row and no claim line; `queue:` reads `doing 0`. The replay asserts both absences where it asserted `doing <case>` and `[claimed: claude (notes-1)]`.
  - notes-2 runs `meshwork start <case>` at "First, take the answer", ahead of the patch that moves to notesync v0.2.0, and the case goes `open→doing`. It still closes last, `doing→done (verify exit 0)`.
  
  Release with `reopen` was chosen over a handoff that hands the case on: it is what the v0.6.0 README and skill teach, and the handoff stays on the ask, which is what is up next.
  
  Proven on this build (meshwork 6e4dfbd): `story/replay.sh --from ~/Documents/code --local-sync` with `MESHWORK_BIN` plays to `Done`. A copy of the story with the `reopen` taken out prints `claimed <24h ago, may be running — leave unless handed to you: <case> (0h)` in notes-2's digest and the replay stops on the new assertion.
  
  For the re-tape: task ids are minted per run, so the case is not nt-ttgkrhj in a fresh tape. Steps shift by two commands, one in notes-1 and one in notes-2. jbrubin-net#jb-66pdza5, the day-0 label task under `app`, is not part of this answer and is still open.
