---
id: mw-4rvgcz1
title: "File every day-0 cli task under app in the full demo's story, the done ones too"
status: done
category: demo/notes
answers: jbrubin-net#jb-66pdza5
verify: "all(contains docs/archive/PLAN-demo-notes.md /moves all four to the category .app./, lacks docs/archive/PLAN-demo-notes.md /moves the two backlog tasks to the category/)"
docs:
  - CLAUDE.md#the-rest-of-the-tree
seq: 5
created: 2026-12-07T20:05Z
---

Answers jbrubin-net#jb-66pdza5. Day 0 of meshwork-demo-notes-app files four tasks under cli: two open in the backlog, which the replay's app_name already moves to app, and two done, "Add new, edit, list and show" and "Show when each note was last edited in list". notes-2 reopens the label, and from there to its close the app's prime counts cli 1 in a story that calls notes an app. app_name moves all four, so no task in the store says cli once the app has its name. The story's script is docs/archive/PLAN-demo-notes.md here; the replay is story/replay.sh in the demo repo.

## log
- 2026-12-07T20:05Z created
- 2026-12-07T20:05Z open→doing — claimed by claude (b06621e2-549b-4bb4-a808-b51e36e0360d)
- 2026-12-07T20:06Z doing→done — verify exit 0 @ 9252360+22

## comments
- 2026-12-07T20:06Z [claude (b06621e2-549b-4bb4-a808-b51e36e0360d)] Answered in meshwork-demo-notes-portfolio at 79740b6, a local commit that is not pushed: GitHub's main is 9452635, so `scripts/demo-full.sh` and any clone from GitHub still leave the two done tasks under `cli` until it is.
  
  What the story does now, in `story/replay.sh`: `app_name` moves every task day 0 filed under `cli` to `app` with `set --cat`, before any session, in the store's own commit (`chore(store): file the app's tasks under app`). That is four tasks: the two open backlog tasks it already moved, and the two done ones, "Add new, edit, list and show" and "Show when each note was last edited in list". No session shows the move.
  
  Every `cli` task was moved, not the label alone: moving one would leave the other done task under `cli` for any query by category, in a story that calls notes an app. A done task's category does move on `set --cat`, where the file sits in the archive, on the pinned v0.5.2 and on this build.
  
  Proven: `story/replay.sh --from ~/Documents/code --local-sync --keep` plays to `Done` on the release the demo repos pin and on meshwork 6e4dfbd, and each kept app store answers 0 to `SELECT count(*) FROM tasks WHERE category='cli'`; the label and the first commands are `app | done`. Before the change the two done tasks were `category: cli` at `story/0-day0` and nothing in the replay touched them.
  
  For the re-tape: from the label's reopen to its close, the app's `prime` rollup has no `cli` entry and `app` counts one more.
