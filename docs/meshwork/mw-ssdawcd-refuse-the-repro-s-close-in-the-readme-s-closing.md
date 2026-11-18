---
id: mw-ssdawcd
title: Refuse the repro's close in the README's closing-tasks fence before its run writes repro.log — a draft in the tree for the owner
status: doing
category: meta/readme
answers: jbrubin-net#jb-jqp7qb4
verify: "all(contains README.md /^meshwork: sa-nmvpyqr stays open: verify failed/, lacks README.md /^\\$ meshwork close sa-jt7zg9w/)"
docs:
  - README.md#closing-tasks
  - README.md#work-loop
seq: 370
created: 2026-11-18T16:45Z
claimed-by: claude (6b560f76-947b-4b82-ac4c-acbe984542bb)
---

Answers jbrubin-net#jb-jqp7qb4. The owner, in this session, 2026-11-18: "respond to the request jb-jqp7qb4". The ask quotes him on meshwork's landing: "it's confusing to try to close the post-mortem instead of trying to close the repro.log before populating it. the post-mortem's only purpose is to show how other unrelated tasks show up in prime. bringing it in there muddies the point."

**Where it stands.** README.md "### closing tasks" refuses `meshwork close sa-jt7zg9w`, the postmortem, on `contains docs/postmortem.md: missing file`. The repro, `sa-nmvpyqr`, is only ever shown closing, in "### work loop". `scripts/demo.sh` already refuses the repro's close before `start` and files no postmortem, so the README and the demo disagree about which close meshwork refuses.

**What changes.** In "### closing tasks" the refused close is the repro's, before anything has written `repro.log`; "### work loop" then starts it, its run writes the log, and it closes. The postmortem stays filed and unclosed: the unrelated task `ready`, `lint` and `prime` show. The refusal keeps its place, its own section ahead of the work loop's `start`, which is the order `scripts/demo.sh` has. Every later fence is checked against a replay of the whole README dumped in full, since gate §9 tolerates lines a transcript omits. No binary change.

**The README is the owner's.** The draft goes into the working tree and stays uncommitted for him; a patch of exactly this task's lines is attached so it can be backed out alone. Any prose the new transcript needs is drafted with it and named in a comment here, his to reword or strike. This task closes after he has committed the README, not before.

## log
- 2026-11-18T16:45Z created
- 2026-11-18T16:45Z open→doing — claimed by claude (6b560f76-947b-4b82-ac4c-acbe984542bb)
