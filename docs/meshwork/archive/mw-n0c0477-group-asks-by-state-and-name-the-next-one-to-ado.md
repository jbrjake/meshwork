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
status: done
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
- 2026-11-13T21:38Z open→doing — claimed by claude (45f7aa02-18ab-49eb-8c25-6305d5317ae6)
- 2026-11-13T21:53Z doing→done — verify exit 0 @ f8c333c+5

## comments
- 2026-11-13T21:53Z [claude (45f7aa02-18ab-49eb-8c25-6305d5317ae6)] Landed in 2b53116 with mw-4aqk818, reshaped in f8c333c.
  
  `asks` counts and orders each direction by what an ask needs next. Under the `asks out (4):` header one line counts all three states — `1 unanswered · 1 being answered · 2 answered and not yet closed here` (`there` for asks in: the close is the asker's) — and the rows follow in that order, oldest first within a state. Last, under asks out: `next: <id> — the oldest answered: read what it was told, adopt that, close it and commit before taking another`. One id, worded as one thing to do. `--json`: `group` on every row (unanswered, being-answered, answered), rows in the same order, and `next` (id or null).
  
  The shape changed between the two commits. The first printed the counts on the header line and the rows under three indented sub-headings. The gate failed at §9: the README pastes an `asks` block, and `asks out (1):` and its two-space row no longer matched. The README is the owner's, so the header and the rows went back to their old spelling and the new information moved to lines of its own. Each row's `answered-by … (<status>)` suffix already says which state it is in, so the sub-headings were not carrying much. If the owner prefers sub-headings, it is a README edit away; 2b53116 has that version.
  
  Changed on the way:
  - The inbound side has a third state it did not list before: asks a done task of this repo answered whose asker has not closed them. `asks` shows them; `prime` and `ready` still count only what is owed (`addressed::inbox_of` is now a filter over `inbound_of`).
  - "Oldest answered" is the oldest ask, not the earliest answer; the test answers the older ask second to pin that.
  - An empty direction keeps its two lines, `asks in (0):` and `(none …)`.
  
  The README's `asks` block replays clean and omits the counts line and `next:`. Listed for the owner; not edited.
  
  On this store today: asks in (2), 2 unanswered; asks out (1), 1 unanswered.
  
  Process note: `start` on this task ran after its code was written, because both asks tasks rewrite the same output and were built together. The red-check said "already green". The test was seen failing before the implementation, by running it.
