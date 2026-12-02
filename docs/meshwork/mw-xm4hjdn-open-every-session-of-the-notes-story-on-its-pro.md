---
id: mw-xm4hjdn
title: "Open every session of the notes story on its prompt, and have notes-1 read the report and both logs before it files the case"
status: doing
category: meta/demo
answers: jbrubin-net#jb-ksqy9e6
verify: "all(contains docs/PLAN-demo-notes.md /a user has filed a new bug report: reports\\/gate-rewrite\\/report\\.md/, contains docs/PLAN-demo-notes.md /prompt-sync-1\\.md/, lacks docs/PLAN-demo-notes.md /only human input/)"
docs:
  - docs/PLAN-demo-notes.md#beat-1--notes-1-meshwork-demo-notes-cli
  - docs/PLAN-demo-notes.md#the-story
seq: 90
created: 2026-12-02T16:50Z
claimed-by: claude (e4d692b3-c14e-4609-a1bb-aead2abb4052)
---

Answers jbrubin-net's ask `jbrubin-net#jb-ksqy9e6`. The owner, in this repo's session on 2026-12-02: "this session, just answer the request jb-ksqy9e6." His words in jbrubin-net's session, which the ask quotes, set the prompts verbatim.

The work is in `../meshwork-demo-notes-portfolio` (the story), not in this tree. No binary change.

**What the story does at 02a705d.** `story/replay.sh` opens notes-1 on `prime`, prints `story/text/report.md` as "the one human input", copies the two logs into `reports/gate-rewrite/` inside the session, and files the case without reading the report or a log. sync-1 and notes-2 open on `prime` with no human input.

**What it does when this is done.**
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

The replay refuses to run a session whose prompt file is missing, takes the report's path from the prompt, and refuses when the report is not at that path or does not name the directory its logs are in.

Done when the story is on GitHub at a commit jbrubin-net can pin, a replay from that commit has exited 0 with its full output read, and the plan here tells the same story. The comment that closes this names the commit.

## log
- 2026-12-02T16:50Z created
- 2026-12-02T16:50Z open→doing — claimed by claude (e4d692b3-c14e-4609-a1bb-aead2abb4052)
