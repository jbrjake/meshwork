---
id: mw-n0c0477
title: "Group asks by state and name the next one to adopt — unanswered, being answered, answered and not yet closed here"
category: capability/asks
seq: 460
relates: [mw-4aqk818]
verify: run cargo test asks_groups_by_state_and_names_next
docs:
  - docs/CASE-STUDY-sessions-on-0.5.md#62-one-line-at-the-moment-it-matters-text
  - docs/CASE-STUDY-sessions-on-0.5.md#35-asks--the-half-of-the-loop-the-tool-does-not-show
status: open
created: 2026-11-13T20:19Z
parent: mw-1z01ga4
---
`asks` lists answered asks together and names none. The owner's rule, typed in three sessions, is
one at a time: close, adopt, commit, next. From his side of the screen: "it's hard for me to tell
which requests remain and which you've dealt with." In one session eight answered asks were closed
in a loop with the adopting work untouched, and six were then reopened.

Done: `asks` prints each direction in three groups, a count on each — unanswered · being answered
· answered and not yet closed here — and, under the last group of asks out, one line
`next: <id>`: the oldest answered ask. The wording names one ask to take and never a list to
clear. `--json` carries the group on each row.

## log
- 2026-11-13T20:19Z created
