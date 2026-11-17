---
id: mw-hqrrc5r
title: "Rework the README's workflow transcripts onto the reworked demo — the repro's run writes its log, every verify reads content — as a draft in the tree for the owner"
category: meta/readme
needs: [mw-jpme29w]
answers: jbrubin-net#jb-9q8rnt7
docs: [README.md#work-loop, README.md#closing-tasks]
verify: "all(lacks README.md /touch repro\\.log/, lacks README.md /--verify \"exists /, contains README.md /cargo test spill::cliff > repro\\.log/)"
status: open
created: 2026-11-17T20:12Z
---
Answers jbrubin-net#jb-9q8rnt7: a quick-start demo where every task closes on a check of what its work wrote, for the README and meshwork's landing to replay.

**Where it stands.** In README.md's workflow section the repro closes on `exists repro.log` after `$ touch repro.log        # stand-in for the actual work`; the postmortem's refused close is on `exists docs/postmortem.md`; the batch's benchmark is on `exists bench/spill.csv`; the fix's `run cargo test spill::batch` runs in a store with no crate.

**What changes, in transcript fences only.** The three `exists` verifies become the deliverable-file shape with a content arm. The work loop starts the repro, runs `cargo test spill::cliff > repro.log 2>&1`, greps the log, comments citing it, and closes. Every later fence is re-pasted from a replay of the whole README, dumped in full, since gate §9 tolerates lines a transcript omits.

**The README is the owner's.** The draft goes into the working tree over his uncommitted edits and stays uncommitted; a patch of exactly this task's lines is attached so it can be backed out alone. Prose is not touched. Sentences the new transcripts make untrue are listed for him in a comment here and put to him in the session. This task closes after he has committed the README, not before.

The release that carries it is his call and is not filed.

## log
- 2026-11-17T20:12Z created
