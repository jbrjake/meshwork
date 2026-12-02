---
id: mw-ayq2fsh
title: "Take every force push out of the notes demo — replay.sh's --rerecord force-pushes main and deletes tags on two public repos, and the plan calls for it"
status: done
category: meta/demo
parent: mw-pgdgnfm
verify: "! /usr/bin/grep -q -i -E -e '--force|force-push|rerecord|:refs/tags/' ../meshwork-demo-notes-portfolio/story/replay.sh docs/PLAN-demo-notes.md"
docs:
  - docs/PLAN-demo-notes.md#the-replay
seq: 10
created: 2026-12-02T20:11Z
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
- 2026-12-02T20:14Z open→doing — claimed by claude (502a8e67-ffdf-4aa0-98cf-5875cf77a1eb)
- 2026-12-02T20:21Z doing→done — verify exit 0 @ 06fafd3+15

## comments
- 2026-12-02T20:21Z [claude (502a8e67-ffdf-4aa0-98cf-5875cf77a1eb)] Removed from `meshwork-demo-notes-portfolio/story/replay.sh`: the `--rerecord` flag and its usage and header lines, `RERECORD`, `push()`'s `--force` branch, `reset_remote()` and its call in `setup()`. `check_recordable()` still refuses a repo past day 0 and now says "--record plays only onto a repo at story/0-day0". The only pushes left in the script are `git push -q origin main [tags]` in `push()` and two `git push -q origin main` on the portfolio. `docs/PLAN-demo-notes.md` lost both sentences: S9's reason is that every replay starts from `story/0-day0`, and `--record` is described as refusing a repo past day 0 and pushing fast-forward only.
  
  Proved on 2026-12-02, with nothing pushed to GitHub and the three real checkouts at the same HEADs before and after:
  - `story/replay.sh --rerecord` and `--record --rerecord` exit 2, "unknown option --rerecord", before the temp dir is made.
  - The default replay, `story/replay.sh --from ~/Documents/code`, on the pinned v0.5.2: exit 0, 548 lines, no "pushed" line.
  - `--record` against local bare remotes, every `https://github.com/jbrjake/` URL rewritten to a scratch directory by `url.<dir>.insteadOf`, credentials off, and a `git` wrapper logging each push. With the remotes holding the recorded story: exit 1 on the new refusal line, no push, no ref moved. With the app and the library at day 0: exit 0, five pushes (`push -q origin main`, with `story/1-report`, `v0.2.0 story/2-answer` and `story/3-resolved` as new tags), every ref that existed still there, each `main` a fast-forward of what it was, no tag moved.
  
  What this leaves for the tasks behind it: with no reset, `--record` cannot run on the public app and library again, since both are past day 0 and it refuses them. How a changed story reaches GitHub is not decided here; it needs a way that only adds commits and tags, and the owner's word before any push.
- 2026-12-02T20:22Z [claude (502a8e67-ffdf-4aa0-98cf-5875cf77a1eb)] The script's change is meshwork-demo-notes-portfolio 886cca3, committed locally and not pushed. Nothing was pushed in any repo.
