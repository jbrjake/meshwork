---
id: mw-azda30t
title: Say in the skill's End step what a stopping session does with a task it still holds
status: blocked
category: skill
discovered-from: mw-ysn12rt
verify: contains .claude/skills/meshwork/SKILL.md /release what you still hold/
docs:
  - .claude/skills/meshwork/SKILL.md#the-loop
seq: 110
created: 2026-12-06T14:42Z
blocked-reason: a question for the director
director-question: "prime now tells a session to leave a doing task another session claimed under 24h ago. A session that wraps up with a task still in doing leaves exactly that claim. Should the skill's End step tell a stopping session to release what it still holds (reopen <id>), so the next session finds the task at the head of the queue and not under the line that says to leave it?"
---

`prime` now tells a session to leave a `doing` task another session claimed under 24 hours ago, unless the director hands it over (the director's ruling of 2026-12-06, recorded on the task this one was filed from).

A session that wraps up with a task still in `doing` leaves exactly such a claim. In the record of 1,592 transcripts that is the commonest fresh claim there is: of 87 claims whose session had ended under an hour before, the next session closed 41 and touched 29 more. Under the new rule each of those waits a day, or takes the director's word to hand it over.

SKILL.md's End step says to lint, commit and set `handoff:` on what is up next. It says nothing about a task the session still holds. The evidence is the comment and the attachments on the task this one was filed from.

Done, if the director says so: the End step tells a session that is stopping to release what it still holds, `reopen <id>`, so the next session finds it at the head of the queue with its log and its handoff, and not under the line that says to leave it.

## log
- 2026-12-06T14:42Z created
- 2026-12-06T14:42Z open→blocked — a question for the director: prime now tells a session to leave a doing task another session claimed under 24h ago. A session that wraps up with a task still in doing leaves exactly that claim. Should the skill's End step tell a stopping session to release what it still holds (reopen <id>), so the next session finds the task at the head of the queue and not under the line that says to leave it?
