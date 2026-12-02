---
id: mw-kx10g4n
title: "Hold a task in the notes story behind the ask to notesync, and show it released when the ask closes"
category: meta/demo
seq: 174
parent: mw-pgdgnfm
answers: jbrubin-net#jb-32cqm5z
docs:
  - docs/PLAN-demo-notes.md#beats
verify: contains docs/PLAN-demo-notes.md /--needs \$ASK/
status: done
created: 2026-12-02T19:52Z
needs: [mw-ayq2fsh]
---
Answers jbrubin-net#jb-32cqm5z. In the tree before the release on the owner's word, 2026-12-02,
in session: "today's once-over needs to be part of this task tree, absolutely, the demo needs to
be done before the release, so the release can be followed by the project site going live. the
other one, too, about a held back task."

The story never shows the asker's half of an ask: `dep add <dependent> --needs <ask>` holding a
task out of `ready`, `why` naming the ask, and the task turning up in `ready` once the ask closes.
jbrubin-net's landing wants that held-then-released moment.

The work is in `meshwork-demo-notes-portfolio`'s `story/` (the beats' patches and
`story/replay.sh`) and in this repo's `docs/PLAN-demo-notes.md` § Beats, which the replay follows.

The constraint the ask names: the dependent cannot be the move to notesync v0.2.0 (Beat 3 step 4),
because the ask's own verify, the contract test, needs v0.2.0 before the ask can close. The
dependent has to be work that genuinely comes after the answer.

Shape: notes-1 files it and runs `dep add <it> --needs $ASK` in Beat 1, with `why` naming the ask;
Beat 3 shows it in `ready` after `close $ASK`. The replay asserts both lines, as it asserts the
beats' others. Prove it on scratch clones with `--from`, never by pushing.

The ask closes in jbrubin-net once its capture of the story shows the `--needs` step; this task
closes when the plan names the step.

## log
- 2026-12-02T19:52Z created
- 2026-12-02T22:27Z open→doing — claimed by claude (dc0fa9eb-610a-4519-b301-0007913eee60)
- 2026-12-02T22:30Z doing→done — verify exit 0 @ ef11e1b+12

## comments
- 2026-12-02T22:30Z [claude (dc0fa9eb-610a-4519-b301-0007913eee60)] Done in `meshwork-demo-notes-portfolio` as 23e0b28, a local commit, not pushed (its `main` is four ahead of origin), and in this repo's `docs/PLAN-demo-notes.md` § Beats: Beat 1 step 17 and 18, Beat 3 step 5. Beat 1's later steps moved down by one.
  
  The held task is "Show a note's changes in the order they happened": a history view in the app. It needs the answer in its own right, not the case: on notesync v0.1.0 the list would sort by timestamp, and the report is a case of that order being wrong. The story never builds it; it stays in the app's backlog at seq 60, its body is `story/text/history.md`, and its verify names a test that does not exist yet.
  
  What the replay now prints, on the release the demo repos pin (0.5.2):
  
  ```
  $ meshwork dep add nt-4f77w3s --needs nt-h5vh4wv
  nt-4f77w3s --needs nt-h5vh4wv added (now: [nt-h5vh4wv])
  $ meshwork why nt-4f77w3s
  nt-4f77w3s blocked by 1:
  - nt-h5vh4wv (open) — verify: run cargo test causal_order_survives_fast_clock
  ```
  
  then `ready` in Beat 1 without the task, and in Beat 3, straight after `close $ASK`:
  
  ```
  $ meshwork ready
  nt-tk5d5es  Export a note as markdown
  nt-0wsk28h  Search notes by text
  nt-pgs1kv8  Show a note's changes in the order they happened
  ```
  
  The replay asserts the ask's id in `why`, the task's absence from the first `ready` and its presence in the second. Proved with `story/replay.sh --from ~/Documents/code`, exit 0, twice; nothing was pushed. The demo README's summary of notes-1 and notes-2 names the step.
  
  Decided here, the owner's to reverse: which work is held (the history view, rather than a release or a reply to the reporter), its title, its seq and its body text.
  
  For jbrubin-net: its ask (jb-32cqm5z) closes on its own capture of the story showing a `--needs` step. The capture comes from the public repos, so it shows the step only after the story is recorded again and pushed, which is the owner's to do.
