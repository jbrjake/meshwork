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
status: done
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
- 2026-12-02T22:31Z open→doing — claimed by claude (dc0fa9eb-610a-4519-b301-0007913eee60)
- 2026-12-02T22:40Z doing→done — verify exit 0 @ a7089bb+13

## comments
- 2026-12-02T22:40Z [claude (dc0fa9eb-610a-4519-b301-0007913eee60)] Done in `meshwork-demo-notes-portfolio` as e94bd04, a local commit, not pushed (its `main` is five ahead of origin), and in this repo's `docs/PLAN-demo-notes.md`. Read against a full replay's output on the release the demo repos pin (0.5.2).
  
  **1. The uncommitted close.** The user's drop sat untracked in the app's `reports/gate-rewrite/` through all three sessions, so the ask's, the label's and the case's closes each printed `closes against an uncommitted tree … on: reports/`. Decided: notes-1 commits the report and both logs as filed, with the case (`docs(reports): keep the gate-rewrite report and both devices' logs as filed`, Beat 1 step 21). A session told to commit as it goes does not leave what it was handed untracked. Every passing close in the replay now goes through one helper, `mw_close`, which requires `verify exit 0` and the note's absence. Watched it fail first: with that commit switched off the replay stopped at the ask's close with `expected the output above not to show: closes against an uncommitted tree`, exit 1. With it on: exit 0, no note anywhere, and the app's clone ends with a clean tree.
  
  **2. The app is not a CLI.** Changed wherever the story speaks: the replay's opening narration and the demo README now say "a notes app", and this plan says "the app" where it said "the cli" (eight places) and "the app and library" where it paired "cli and sync". Not changed, because each is day-0 history or the public repo's name, and those are the owner's word (held on a question for him as mw-2jkvw72): the repo `meshwork-demo-notes-cli`; its crate description, "Notes on the command line, synced between devices with notesync."; its README; the category `cli` on its backlog, which `prime` prints; the patch file names, which follow the repo's short name and which the replay prints.
  
  **3. The once-over.** Read every prompt, command, close, refusal and verify in order. What a reader would trip on, and what was done:
  - The label's reopen (the ask's own example). Day 0's body accepts "edited in N minutes" for another device's fast clock; the reopen comment called "edited in 5 minutes" a bug without saying why this one differs. `label-reopen.md` now says it: the clause the task pins changed, and now the phone's own edit, made a moment ago on a correct clock, reads as in the future.
  - The case's close said "With the ask answered and the label fixed, the re-enactment passes", as if the label fix made it pass. It has passed since the move to v0.2.0; the case closes last because the label was reopened under it. The narration and Beat 3 step 11 say that.
  - The epilogue orders status changes by date, then task id. Stamps are to the minute and the store keeps no finer order across tasks, so inside one minute the case's `done` can print above the label's `open` that preceded it (it did in one run). The query is unchanged; the narration and the plan now say rows within a minute list by task. Left for the owner to weigh: ordering the epilogue task by task instead.
  - `story/text/smoking-gun.md` was never read; the replay passes that comment inline. Removed.
  - The plan's epilogue queries had drifted from the script's (no filter to the two repos, no `ord`). Brought in line.
  - Read and left alone, because they follow: the three prompts; the refused close on pull-first and its `git checkout`; `why` on the rename task naming per-field merge; the ask's cover of the clause and the contract test red on v0.1.0; sync-1 reading the ask where it lives; the repin (not reopen) of the conflict task, whose sentence still holds; notes-2's audit naming the ask stale and the label a re-open candidate; each `start` red before its patch.
  
  Proved with `story/replay.sh --from ~/Documents/code` and with the record probe against scratch bare remotes; nothing was pushed.
  
  For jbrubin-net: jb-wna00eq closes on a dated line in its own body once that repo has read the story at e94bd04.
- 2026-12-03T18:58Z [claude (4b228d16-008b-475a-aa6e-c7086f21717e)] One thing has moved since the report above, which otherwise stands. The director answered the held question on 2026-12-03: the app's repo is `jbrjake/meshwork-demo-notes-app`, renamed on GitHub that day (the old URL redirects). The story follows it in `meshwork-demo-notes-portfolio` at `bc50353`, a local commit on top of `e94bd04`, not pushed: refs read `meshwork-demo-notes-app#nt-…`, patches are named `-app-`, and the app's backlog prints as `app`, never `cli`. mw-2jkvw72 has the whole of it.
  
  For jbrubin-net: read the story at `bc50353`, not `e94bd04`. The tapes and specimens under `site/tapes/meshwork/` and `site/specimens/meshwork/` name the old repo in ten files and want re-taping from it.
- 2026-12-03T19:07Z [claude (4b228d16-008b-475a-aa6e-c7086f21717e)] The story is on GitHub at `bc50353` in `meshwork-demo-notes-portfolio`, pushed on the director's word on 2026-12-03 with the app at `c878936` and the library at `cb6647f`. The report two comments up stands, with one thing moved since: the app's repo is `jbrjake/meshwork-demo-notes-app`. Refs read `meshwork-demo-notes-app#nt-…`, patches are named `-app-`, and the app's backlog prints as `app`, never `cli`. `scripts/demo-full.sh` plays it from GitHub, exit 0.
  
  For jbrubin-net: read the story at `bc50353`, not `e94bd04`. The tapes and specimens under `site/tapes/meshwork/` and `site/specimens/meshwork/` name the old repo in ten files and want re-taping from it.
