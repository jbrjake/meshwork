---
id: mw-8k2ebh8
title: "Go over the notes story end to end — no close against the user's uncommitted reports, the app called an app rather than a CLI, every step following from the last"
category: meta/demo
seq: 178
parent: mw-pgdgnfm
answers: jbrubin-net#jb-wna00eq
docs:
  - docs/PLAN-demo-notes.md#the-replay
verify: "all(contains docs/PLAN-demo-notes.md /closes against an uncommitted tree/, lacks docs/PLAN-demo-notes.md /[Tt]he cli\\b/)"
status: open
created: 2026-12-02T19:52Z
needs: [mw-ayq2fsh]
---

Answers jbrubin-net#jb-wna00eq. In the tree before the release on the owner's word, 2026-12-02,
in session: "today's once-over needs to be part of this task tree, absolutely, the demo needs to
be done before the release, so the release can be followed by the project site going live."

The ask quotes the owner verbatim; read it whole first:
`(cd ../jbrubin-net && docs/meshwork/meshwork show jb-wna00eq)`. Three parts:

1. **The uncommitted close.** notes-2's close of the case (Beat 3 step 11) prints `note: … closes
   against an uncommitted tree — this close checked nothing but its verify on: reports/`: the
   user's drop, which the replay leaves untracked in the app's `reports/gate-rewrite/`. Where the
   drop lives, or what a session does with it, is ours to decide; the replay then asserts that no
   close prints the note.
2. **The app is not a CLI.** Its user edits on a laptop and a phone. Name it an app, a UI or a
   frontend wherever the story says it; this plan says "the cli" eight times. Renaming the repo
   `meshwork-demo-notes-cli` is ours to propose and the owner's word, since it is a public repo.
3. **A once-over.** Each prompt, what each command shows and why it runs, each close and refusal,
   what each verify proves, and anywhere a reader following step by step would trip — the ask
   names one, the day-0 label task's body against the reopen's comment.

Kept on the owner's word: the label task's reopen on spec change (tape step 33).

Taken last, after the binary's changes and the held task, so it reads the story as the release
prints it; `MESHWORK_BIN` points the replay at a candidate build. Prove changes on scratch clones
with `--from`, never by pushing.

## log
- 2026-12-02T19:52Z created
