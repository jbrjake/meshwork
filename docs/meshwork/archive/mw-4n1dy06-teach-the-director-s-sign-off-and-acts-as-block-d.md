---
id: mw-4n1dy06
title: Teach the director's sign-off and acts as block --director and reopen --answer — drop the verify that waits for a line the director writes
parent: mw-x1fsgma
category: docs/skill
seq: 20
verify: "all(lacks .claude/skills/meshwork/references/verifies.md /a line they write/, contains .claude/skills/meshwork/references/verifies.md /only the director can/)"
docs: [.claude/skills/meshwork/references/verifies.md, docs/pending/CASE-STUDY-sessions-on-0.6.md#33-things-only-he-can-do]
status: done
created: 2026-12-25T01:32Z
---

`references/verifies.md`, in its bullet on a ruling or a pick only the director
makes, teaches a verify that waits on a dated line the director writes in the
task file, "and the director
writes the line; you never do". He does not edit task files. In four sessions
on 0.6 that shape produced one agent writing his line itself and three in which
he had to grant permission in chat to type it (case study §3.3).

The change is to the reference only; the binary does not move:

- Delete the hand-written-line shape and its regex.
- Say in its place that a release, an install, a publish or an approval only
  the director can give is held the same way a question is:
  `block <id> --director "<what is asked of them>"`, and when they say it is
  done, `reopen <id> --answer "<their words>"`. The check is the line that
  leaves, which the page already gives: the `contains <task-file>` regex that
  ends `director answered$`.
- Keep: `--answer` takes only words they said in this session.

Before closing, search the repo for the deleted regex's last word,
`published`: a test, DESIGN or a fixture may carry the same shape and should
say the same thing.

## log
- 2026-12-25T01:32Z created
- 2026-12-25T02:03Z open→doing — claimed by claude (fdbbc65d-07ee-4b54-8c44-125228251f4d)
- 2026-12-25T02:11Z doing→done — verify exit 0 @ 5e36dca+6

## comments
- 2026-12-25T02:11Z [claude (fdbbc65d-07ee-4b54-8c44-125228251f4d)] `references/verifies.md` holds an act only the director can do the way it holds a question: `block <id> --director "<what is asked of them>"`, then `reopen <id> --answer "<their words>"`. The one check it gives on a task's own file is the `director answered` line, and `e2e::verify_waits_on_the_director_answered_line` holds the page to that one check (red against the text before: 2, not 1). DESIGN §6's transition row says the same.
  
  Searched for `published`. One hit carries the shape, `tests/suite/lint_channel.rs` (`zz-yr03`), and it stays: it holds `verify-self-satisfying` reading a year class in a pattern that stores written before this still carry. The binary did not move: `block --help` and `prime` call what is held a question.
