---
id: mw-zb6br4v
title: Say in authoring.md that `add --from` also asks about a task this session closed
parent: mw-n4csnfp
category: skill
seq: 20
verify: contains .claude/skills/meshwork/references/authoring.md /this session closed/
docs:
  - .claude/skills/meshwork/references/authoring.md#one-task
status: done
created: 2026-12-06T14:04Z
---
`references/authoring.md` says `add --from <id>` asks whether the new task
is a step of that one when the session holds `<id>` in `doing`. The binary
asks in a second case, with different advice:

    from <id>, which this session closed — was this a step of it? Reopen it
    and finish there, or keep the new task if it is separate work.

Done: the sentence covers both cases and what to do in each.

## log
- 2026-12-06T14:04Z created
- 2026-12-06T14:04Z open→doing — claimed by claude (1142fc3e-6f75-4b80-b1dc-62747e75263d)
- 2026-12-06T14:12Z doing→done — verify exit 0 @ 087a2a8+29
