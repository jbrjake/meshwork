---
id: mw-ayq2fsh
title: "Take every force push out of the notes demo — replay.sh's --rerecord force-pushes main and deletes tags on two public repos, and the plan calls for it"
status: open
category: meta/demo
parent: mw-pgdgnfm
verify: "! /usr/bin/grep -q -i -E -e '--force|force-push|rerecord|:refs/tags/' ../meshwork-demo-notes-portfolio/story/replay.sh docs/PLAN-demo-notes.md"
docs:
  - docs/PLAN-demo-notes.md#the-replay
seq: 10
created: 2026-12-02T20:11Z
handoff: |
  FIRST, before any other task. The owner, 2026-12-02, in session: "YOU
  NEED TO ABSOLUTELY MAKE
  SURE THAT HAPPENS BEFORE ANYTHING ELSE AS THE TOP PRIORITY NEXT
  SESSION". A force push is never
  acceptable, never proposed, never a step in any plan.
  
  The body lists every line: replay.sh's `--rerecord`, `push()`'s
  `--force` branch,
  `reset_remote()` and its call, `check_recordable()`'s reset offer, and
  PLAN-demo-notes.md lines
  163 and 416. Remove them, re-run the default replay locally with
  `--from` on scratch clones, close
  on the verify (legacy shell: `close` asks for approval), commit in
  meshwork-demo-notes-portfolio
  and meshwork, and push nothing. The license, held-task and once-over
  tasks wait on this one.
---

The owner, 2026-12-02, in session: "WE'RE NOT DOING A FORCE PUSH EVER"; "IT IS NEVER EVER EVER
ACCEPTABLE TO EVEN CONSIDER A FORCE PUSH"; and, of taking it out of the demo: "YOU NEED TO
ABSOLUTELY MAKE SURE THAT HAPPENS BEFORE ANYTHING ELSE AS THE TOP PRIORITY NEXT SESSION".

Nobody asked for it. An agent session planned it (4936ff6, 2026-10-02) and built it the same day
(593377b in meshwork-demo-notes-portfolio).

Remove:
- `meshwork-demo-notes-portfolio/story/replay.sh`: the `--rerecord` flag (usage line 8, header
  lines 19–20, `RERECORD` at 36 and 44); `push()`'s `--force` branch (215–216); `reset_remote()`
  whole (255–263), which force-pushes `story/0-day0` onto `main` and deletes the story tags and
  `v0.2.0` on GitHub; and its call in `setup()` (273). `check_recordable()` (250) still refuses a
  repo already past day 0, and its message stops offering a reset.
- `docs/PLAN-demo-notes.md` lines 163 and 416, which say a re-record force-pushes.

What stays true after: the replay never force-pushes and never deletes a remote ref.

Prove it locally: the default replay on scratch clones (`--from`) still passes, and pushes
nothing. Commit in both repos; push nothing without the owner's word.

The verify is legacy shell because the script sits in a sibling repo the DSL cannot read. It
passes when neither file names `--force`, a force push, `rerecord` or a `:refs/tags/` deletion;
checked red against both files as they stand and green against copies with those lines stripped.

## log
- 2026-12-02T20:11Z created
- 2026-12-02T20:11Z handoff by claude (31f8785e-5f34-4a8b-9f2a-3491c26f6126)
- 2026-12-02T20:11Z handoff by claude (31f8785e-5f34-4a8b-9f2a-3491c26f6126)
