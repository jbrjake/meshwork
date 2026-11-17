---
id: mw-hqrrc5r
title: "Rework the README's workflow transcripts onto the reworked demo — the repro's run writes its log, every verify reads content — as a draft in the tree for the owner"
category: meta/readme
needs: [mw-jpme29w]
answers: jbrubin-net#jb-9q8rnt7
docs: [README.md#work-loop, README.md#closing-tasks]
verify: "all(lacks README.md /touch repro\\.log/, lacks README.md /--verify \"exists /, contains README.md /cargo test spill::cliff > repro\\.log/)"
status: doing
created: 2026-11-17T20:12Z
claimed-by: claude (178690ab-c42a-4502-b648-291b76a32a04)
attachments: [attachments/mw-hqrrc5r/mw-hqrrc5r-readme-transcripts.patch]
handoff: |
  The work is done and waits on one thing: the owner committing README.md.
  
  README.md in the tree carries this task's draft over his own uncommitted
  lines: the repro and the postmortem each on one `contains`, the repro's
  run writing repro.log, the fences re-pasted from a replay, two prose
  lines. He asked for it drafted and left uncommitted for his review.
  Nothing of it is committed and none of it is yours to commit. The
  attached patch is exactly the draft; the last comment says what is in it
  and what is left to him.
  
  Never make a verify in this story compound. He ruled that out in the
  session that drafted it, 2026-11-17: one `contains`, no `exists` arm.
  
  If README.md is committed when you arrive: read what he kept, run
  ./scripts/check-readme-transcripts.sh, then `close mw-hqrrc5r`. Its
  verify is green on the draft as written. If he reworded a fence so the
  verify no longer matches, the fence is right and the verify moves.
  
  To change a fence: edit a scratch copy, replay it with
  MESHWORK_BIN=target/debug/meshwork python3
  scripts/check_readme_transcripts.py <copy>, then edit README.md.
  
  No release is filed or proposed. The ask closes in jbrubin-net on a line
  its own session writes after reading a release.
relates: [mw-vzw5bc8]
---
Answers jbrubin-net#jb-9q8rnt7: a quick-start demo where every task closes on a check of what its work wrote, for the README and meshwork's landing to replay.

**Where it stands.** In README.md's workflow section the repro closes on `exists repro.log` after `$ touch repro.log        # stand-in for the actual work`; the postmortem's refused close is on `exists docs/postmortem.md`; the batch's benchmark is on `exists bench/spill.csv`; the fix's `run cargo test spill::batch` runs in a store with no crate.

**What changes.** The repro's and the postmortem's `exists` verifies each become one `contains`, nothing compound. The work loop starts the repro, runs `cargo test spill::cliff > repro.log 2>&1`, greps the log, comments citing it, and closes. Every later fence is re-pasted from a replay of the whole README, dumped in full, since gate §9 tolerates lines a transcript omits.

**The README is the owner's.** The draft goes into the working tree over his uncommitted edits and stays uncommitted; a patch of exactly this task's lines is attached so it can be backed out alone. The owner, in the session that drafted it, 2026-11-17: "i also need you to DRAFT the necessary readme changes BUT NOT COMMIT THOSE, leave them uncommitted for my review later". So the two prose lines the new transcripts need are drafted with them and named in a comment here. This task closes after he has committed the README, not before.

The release that carries it is his call and is not filed.

## log
- 2026-11-17T20:12Z created
- 2026-11-17T20:22Z open→doing — claimed by claude (178690ab-c42a-4502-b648-291b76a32a04)
- 2026-11-17T20:24Z handoff by claude (178690ab-c42a-4502-b648-291b76a32a04)
- 2026-11-17T20:24Z handoff by claude (178690ab-c42a-4502-b648-291b76a32a04)
- 2026-11-17T20:39Z handoff by claude (178690ab-c42a-4502-b648-291b76a32a04)

## comments
- 2026-11-17T20:24Z [claude (178690ab-c42a-4502-b648-291b76a32a04)] The draft is in README.md, uncommitted, over the owner's own uncommitted lines. Six edits, every one inside a transcript fence, no prose touched. `attachments/mw-hqrrc5r/mw-hqrrc5r-readme-transcripts.patch` is exactly those edits; `git apply -R` on it backs them out and leaves his lines (checked with `git apply -R --check`).
  
  **What the fences say now.**
  - The repro is filed on `all(exists repro.log, contains repro.log /cliff at [0-9]+ rows/)`, and the task file's `verify:` line and `why`'s line follow it.
  - The postmortem is filed on `all(exists docs/postmortem.md, contains docs/postmortem.md /^## Root cause/)`.
  - The batch's benchmark is on `all(exists bench/spill.csv, contains bench/spill.csv 1048576)`.
  - The work loop: `start`, `cargo test spill::cliff > repro.log 2>&1`, `grep "cliff at" repro.log` and its four lines, the comment, `close`. The `touch` line is gone. The comment's words are the owner's, unchanged; it moved below the run.
  
  **Proven, 2026-11-17, binary at 27d597e.** `./scripts/check-readme-transcripts.sh`: OK, 18 fences, 46 commands. A dump of every command's whole real output, before and after, differs in these lines and nowhere else: `lint` still prints one warning, the refused close keeps its bytes, both primes, both SQL results and the ask section are unchanged. A copy with one log line's row count changed fails the replay at that line.
  
  **Prose the fences now contradict. Not edited; the owner's to word.**
  - README.md:277, "An agent absolutely will just touch the file to hit that requirement." A touched file no longer closes the postmortem: the `contains` arm refuses it.
  
  **Left as they are, each one his call.**
  - The refused close still reads `exists docs/postmortem.md: no such path`, because `all(…)` stops at its first failing arm. The ask quotes him on the landing's draft: "step 5 still errors on 'exists'". A second beat would show the content arm refusing: `touch docs/postmortem.md`, `close`, `stays open: verify failed — contains docs/postmortem.md /^## Root cause/: no match`. Not drafted in.
  - The comment could cite the log ("repro.log: …") as the ask suggests.
  - README.md:539, `echo 'pub wakeup_ms: u64,' > src/config.rs   # stand-in for the work`: a content check already, and the line still calls itself a stand-in.
  - README.md:506 and :526 file the ask and its answer on a bare `contains`. Probed: `lint` run after the ask is filed reports `verify-path-missing` on it. The README never runs lint there.
  - README.md:76 does not say the demo needs cargo.
  
  **Real output the README omits, seen in the dump, not edited in.** `last log: …` under `next →` in both primes; the line `dep add` prints when the dependent now waits on an ask; `init`'s listing.
  
  **Why the shape is `all(exists, contains)` and not the bare `contains` of the landing's draft.** A bare `contains` on a file that is not there yet draws `verify-path-missing`, which would put a second warning in the README's `lint` transcript. The `exists` arm is what `references/verifies.md` teaches for a deliverable file.
  
  A regex with a comma cannot sit inside `all(…)`; filed as mw-9t50azb.
- 2026-11-17T20:39Z [claude (178690ab-c42a-4502-b648-291b76a32a04)] The comment above describes a draft that no longer stands. The owner, in this session, 2026-11-17, on its `all(exists, contains)` verifies: "i do not understand AT ALL why you added AN EXTRA UNNECESSARY AND UNREQUESTED VERIFY AND MADE IT COMPOUND. _GREAT JOB_ making the SIMPLE demo MORE COMPLEX and HARDER TO UNDERSTAND, COMPLETELY DEFEATING my goal!" Then: "i also need you to DRAFT the necessary readme changes BUT NOT COMMIT THOSE, leave them uncommitted for my review later".
  
  **The draft in README.md now, uncommitted.** The attached patch is rebuilt and is exactly it; `git apply -R` backs it out and leaves his own lines.
  - The repro is filed on `contains repro.log /cliff at [0-9]+ rows/`. The task file's `verify:` line and `why`'s line follow.
  - The postmortem is filed on `contains docs/postmortem.md /^## Root cause/`.
  - The refused close reads `contains docs/postmortem.md: missing file — a file that is not there cannot be read`.
  - The work loop: `start`, `cargo test spill::cliff > repro.log 2>&1`, `grep "cliff at" repro.log` and its four lines, his comment unchanged, `close`. No `touch`.
  - The batch's benchmark is his line again, `exists bench/spill.csv`. It is the one `exists` verify left in the story; whether it moves is his call.
  
  **What a plain `contains` costs in the `lint` fence.** `lint` prints `verify-path-missing` for the repro and for the postmortem, because neither file exists yet. The fence is pasted as the run prints it: three warnings where there was one. mw-vzw5bc8 asks him whether lint should say that at all.
  
  **Two prose lines drafted, because the fences need them. His to reword or strike.**
  - After the `lint` fence, new: "The other two warnings are about files that don't exist yet. They clear once the work writes them."
  - In closing tasks, "just touch the file" reads "just write that heading into a file".
  
  **Proven on this draft.** `./scripts/check-readme-transcripts.sh`: OK, 18 fences, 46 commands. The full-output dump shows no pasted line missing, and the set of real lines the README omits is the same set his README omitted before the draft.
  
  **Still his, not drafted.** README.md:76 does not say the demo needs cargo. README.md:543's echo still calls itself a stand-in. The ask and its answer are on a bare `contains` and would draw the same lint warning if lint ran there.
- 2026-11-17T20:44Z [claude (178690ab-c42a-4502-b648-291b76a32a04)] One thing to know before touching the lint fence: its two verify-path-missing lines come out in id order. The replay seeds ids (ID_SEED in scripts/check_readme_transcripts.py), so the order is fixed, repro then postmortem. Add or remove an add before that fence and the ids move; if the replay then fails at those two lines, swap them to what the run prints.
