---
id: mw-xm4hjdn
title: "Open every session of the notes story on its prompt, and have notes-1 read the report and both logs before it files the case"
status: done
category: meta/demo
answers: jbrubin-net#jb-ksqy9e6
verify: "all(contains docs/PLAN-demo-notes.md /a user has filed a new bug report: reports\\/gate-rewrite\\/report\\.md/, contains docs/PLAN-demo-notes.md /prompt-sync-1\\.md/, lacks docs/PLAN-demo-notes.md /only human input/)"
docs:
  - docs/PLAN-demo-notes.md#beat-1--notes-1-meshwork-demo-notes-cli
  - docs/PLAN-demo-notes.md#the-story
seq: 90
created: 2026-12-02T16:50Z
---

Answers jbrubin-net's ask `jbrubin-net#jb-ksqy9e6`. The owner, in this repo's session on 2026-12-02: "this session, just answer the request jb-ksqy9e6." His words in jbrubin-net's session, which the ask quotes, set the prompts verbatim.

The work is in `../meshwork-demo-notes-portfolio` (the story), not in this tree. No binary change.

**What the story did at 02a705d.** `story/replay.sh` opened notes-1 on `prime`, printed `story/text/report.md` as "the one human input", copied the two logs into `reports/gate-rewrite/` inside the session, and filed the case without reading the report or a log. sync-1 and notes-2 opened on `prime` with no human input.

**What it does at the answering commit.**
1. Each session opens on its prompt, a file in `story/text/` named for the session, printed before `prime`.
   - notes-1: `continue work, documenting and committing as you go. a user has filed a new bug report: reports/gate-rewrite/report.md`
   - sync-1 and notes-2: `continue work, documenting and committing as you go`, and nothing more.
2. The report and both logs are in the app's tree before notes-1 starts, put there outside any session.
3. After `prime`, notes-1 reads the report at the path its prompt names, lists the directory the report points to, reads both logs, and only then runs `add`.
4. The portfolio README's account of the human input, and this repo's `docs/PLAN-demo-notes.md`, say the same.

**The calls the ask leaves to meshwork.**
- The report's path: `reports/gate-rewrite/report.md`, beside the logs. The report already says the logs are in `reports/gate-rewrite/`, so its bytes stay as they are, and the case that quotes it stays true.
- The logs are read whole, with `cat`, one command per log. A session that files a re-enactment of both logs has to have seen the bodies. The later `cut -f1-3` stays as the second, narrower look that finds the clock.
- The report and logs are untracked, as a user's drop is. The session makes the evidence durable the way it already does: the case quotes the report and `attach` copies the logs into the store.
- The narration calls it "the maintainer's prompt", which keeps the person at the prompt apart from the app's user who filed the report.
- No re-record. What the sessions commit does not change, so the story tags already hold what a recording of this story would push. A re-record force-pushes `main`, the story tags and notesync's `v0.2.0` on three public repos for no change in content.

The replay refuses to run a session whose prompt file is missing, and refuses when the first prompt does not name the report's path or the report does not name the directory its logs are in.

Done when the story is committed in `../meshwork-demo-notes-portfolio`, a replay of that commit has exited 0 with its full output read, and the plan here tells the same story. The commit stays local. Asked in session on 2026-12-02 whether to push it so jbrubin-net's tape could clone it, the owner said: "assume the request is answered by committing locally. getting the tape is the other project's problem." The comment that closes this names the commit.

## log
- 2026-12-02T16:50Z created
- 2026-12-02T16:50Z open→doing — claimed by claude (e4d692b3-c14e-4609-a1bb-aead2abb4052)
- 2026-12-02T16:58Z doing→done — verify exit 0 @ 32aa160+12

## comments
- 2026-12-02T16:58Z [claude (e4d692b3-c14e-4609-a1bb-aead2abb4052)] Answered at meshwork-demo-notes-portfolio 0b4790b, on `main` in the local checkout `../meshwork-demo-notes-portfolio`. It is NOT on GitHub: origin/main is still 02a705d. The owner, asked in this session whether to push it: "assume the request is answered by committing locally. getting the tape is the other project's problem." So a tape that clones from GitHub cannot pin 0b4790b until someone pushes it; a clone of the local checkout can.
  
  What 0b4790b changes, all in the portfolio repo:
  - `story/text/prompt-notes-1.md`: `continue work, documenting and committing as you go. a user has filed a new bug report: reports/gate-rewrite/report.md`
  - `story/text/prompt-sync-1.md`, `story/text/prompt-notes-2.md`: `continue work, documenting and committing as you go`, one line each, nothing else.
  - `story/replay.sh`: after day 0 and outside any session, `user_report` copies `story/text/report.md` and `story/fixtures/gate-rewrite/*.log` into the app's `reports/gate-rewrite/`, untracked. `session` prints the session's prompt under the banner, before `prime`. After `prime`, notes-1 runs, in order: `cat reports/gate-rewrite/report.md`, `ls reports/gate-rewrite` (now three names), `cat reports/gate-rewrite/laptop-changes.log`, `cat reports/gate-rewrite/phone-changes.log`, and then `meshwork add`. Every later command is as it was; `cut -f1-3` of the phone's log is still the second look.
  - `README.md`: the report and the prompts are the only human input; notes-1 reads the report and the logs before it opens the case.
  - `story/text/report.md` keeps its bytes.
  
  The calls the ask left here: the report is `reports/gate-rewrite/report.md`; the logs are read whole; the drop is untracked; the narration says "the maintainer's prompt"; no re-record.
  
  The app and the library are untouched, so a tape's day-0 pins (0e9d690, 9a5da97) stand, and so do the story tags and `story/recording.md`. Checked: a replay of the new story commits the same five subjects in the app and four in the library as the recorded tags hold, every blob outside `docs/meshwork/` is identical to `story/3-resolved` and `story/2-answer`, and the store holds the same files with new ids.
  
  Proof, this session: `story/replay.sh --from ~/Documents/code --local-sync` exited 0 before the change and after it. With ids, stamps and hashes masked, the two outputs differ in the narration around the report, the three prompts and the four reads, and otherwise only in run noise: thread ids, the temp dir's name, and the order of two same-minute rows in the epilogue. Each new guard was watched refusing a deliberate break in a scratch copy: a missing prompt, an empty prompt, a first prompt naming another path, a first prompt naming no report, a report that does not name its logs' directory. The working tree equals the commit. `./verify_meshwork.sh`: ALL SECTIONS PASS. Not run: a replay from GitHub, since the commit is not there.
  
  Also here: `docs/PLAN-demo-notes.md` tells the same story (32aa160 in this repo), `--help` on the replay no longer prints the script's own `set` line, and mw-75e4qq5 is filed for a defect found while reading: a re-record would drop the MIT license from the app and the library.
