---
id: mw-f0wz3y8
title: "Reword prime's context line in the owner's words — don't start new tasks at 75%, start wrapping up to hand off; say nothing that reads as close it now"
status: done
category: docs/readme
discovered-from: mw-11x30q8
verify: "all(contains src/cli/prime.rs /mind your context: at 75% of the window/, lacks .claude/skills/meshwork/SKILL.md /nothing measures it/, lacks CLAUDE.md /close what is in hand/, run cargo test e2e::prime_footer_rules)"
docs:
  - docs/DESIGN-meshwork.md
seq: 176
created: 2026-12-03T15:16Z
---

The owner, 2026-12-03, in session, of the footer's third line: "what do you think of this
verbiage instead? … `mind your context: at 75% of the window, don't start new tasks; start
wrapping up to handoff to a new session`", then: "swap it in, with your 'hand off' space
change."

The line, as `prime` prints it:

    mind your context: at 75% of the window, don't start new tasks; start wrapping up to hand off to a new session

Why it is loose about what wrapping up is, in his words: "the looseness is to give the agent
more flexibility, so it hopefully is less likely to use the urgency or directness of the
guidance as an excuse to close a task prematurely." The line it replaces said to close what is
in hand; this one must not, and neither may the skill's rule or CLAUDE.md's step, which carried
the same instruction.

Changes: the FOOTER constant, the two tests that hold it, DESIGN §7b's quoted line with the
reason for the looseness, MW-L6, the skill's rule and CLAUDE.md's session ritual step 5.

The README pastes the old wording twice, in an edit the owner has uncommitted. That file is
his: the two lines change only on his word.

## log
- 2026-12-03T15:16Z created
- 2026-12-03T15:16Z open→doing — claimed by claude (78ff9b40-773c-46fc-9d3a-893666ef7bc5)
- 2026-12-03T15:20Z doing→done — verify exit 0 @ b31b3ab+13

## comments
- 2026-12-03T15:20Z [claude (78ff9b40-773c-46fc-9d3a-893666ef7bc5)] Landed as b31b3ab; the gate exited 0 over the tree with the README's two lines updated. During the work the owner said in session: "update the readme as well for the change", so both pastes carry the new line, bytes as the binary prints them; that edit to README.md stays uncommitted for him. No tracked file carries the first wording.
