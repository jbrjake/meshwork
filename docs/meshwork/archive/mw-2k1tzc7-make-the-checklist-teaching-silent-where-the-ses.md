---
id: mw-2k1tzc7
title: "Make the checklist teaching silent where the session has no task tool — skip it, say nothing, give no advice on turning it on"
status: done
category: skill
parent: mw-1z01ga4
relates: [mw-t9j81c4]
verify: "all(lacks .claude/skills/meshwork/references/checklist.md /say so to the owner|search the session/, contains .claude/skills/meshwork/references/checklist.md /says nothing about it/, contains .claude/skills/meshwork/SKILL.md /say nothing/, lacks .claude/skills/meshwork/SKILL.md CLAUDE_CODE, lacks .claude/skills/meshwork/references/checklist.md CLAUDE_CODE)"
docs:
  - .claude/skills/meshwork/SKILL.md#session-ritual
seq: 500
created: 2026-11-13T23:45Z
---

The owner, in the transcript of 2026-11-13, after being shown that a settings line turns the
task-tracking tools on for good: "yeah keep the task stuff then, just don't note to users when
it's off or on. if someone wants it on, they turn it on. if it's not in the tools, just don't try
to use it."

So the checklist teaching stays, and it goes quiet where the tools are not.
`.claude/skills/meshwork/references/checklist.md` tells an agent whose session has neither tool to
search the session's tools for them by name, and then to "say so to the owner in one line". Both
go. The skill's session-ritual bullet says "With its tools" and nothing about a session without
them.

Done:

- The reference says: use whichever tool the session has; a session with neither keeps no
  checklist and says nothing about it — no note that it is missing, no search for it, no word on
  how to turn it on.
- The session-ritual bullet in SKILL.md says the same in a clause, so an agent without the tools
  learns to stay quiet without opening the reference. The body stays inside its 8,192 bytes.
- Nothing in the skill names a settings key or an environment variable.

## log
- 2026-11-13T23:45Z created
- 2026-11-13T23:45Z open→doing — claimed by claude (a0211ecd-998d-44d0-907b-363b26543281)
- 2026-11-13T23:47Z doing→done — verify exit 0 @ 12a5a91+4

## comments
- 2026-11-13T23:47Z [claude (a0211ecd-998d-44d0-907b-363b26543281)] What landed.
  
  `references/checklist.md` ends: "Use whichever the session has. A session that has neither keeps no checklist and says nothing about it: no note that it is missing, no looking for it, no word on how to turn it on. The store is the record either way." The sentences that told an agent to search the session's tools by name, and then to tell the owner in one line, are gone. Its opening no longer offers itself to an agent that "cannot find the session's task-tracking tool".
  
  The session-ritual bullet in SKILL.md gained "No tools: skip it, say nothing." so the rule is read without opening the reference. To fit, "It is the display and the store is the record: nothing lives only there." became "It is the display, the store the record." The clause that went is still said twice elsewhere: the reference's "Nothing lives only on the checklist", and the four rules' "a checklist, or a numbered list in a handoff, is not the ledger". The body is 8,190 bytes, as it was.
  
  Nothing in the skill names a settings key or an environment variable; the verify holds that for both files.
  
  mw-6xvnv53, the back-out this replaces, is dropped with the owner's ruling as its reason. Its first comment keeps the docs' words and the measurement that led to the ruling.
