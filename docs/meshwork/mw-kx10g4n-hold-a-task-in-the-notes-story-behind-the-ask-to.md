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
status: open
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
