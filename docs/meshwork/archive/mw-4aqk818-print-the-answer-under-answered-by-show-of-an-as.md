---
id: mw-4aqk818
title: "Print the answer under answered-by — show of an ask, and asks, carry the answering task's last comment or handoff line, read through the registry"
category: capability/asks
seq: 450
verify: run cargo test show_ask_prints_the_answer
docs:
  - docs/CASE-STUDY-sessions-on-0.5.md#62-one-line-at-the-moment-it-matters-text
  - docs/CASE-STUDY-sessions-on-0.5.md#35-asks--the-half-of-the-loop-the-tool-does-not-show
status: done
created: 2026-11-13T20:19Z
parent: mw-1z01ga4
---
`show <ask>` prints `answered-by <id> (done)`. What the answerer wrote is a comment on a task in
another store, one `cd` and one `show` away per id. Three incidents, two at heat 3, are an agent
arguing from its own task bodies, or running ahead, before reading it — "read what they wrote you
on the tasks too."

Done: under `answered-by`, `show <ask>` and `asks` print the answering task's last comment, or its
handoff line when it has no comment — read from the sibling store through the portfolio registry,
read-only, sanitized and capped like every foreign text seam (DESIGN §12b). A sibling that is
unregistered or unreadable prints the `answered-by` line as now and says the text could not be
read. `--json` carries the text.

This is the read that lets an asker stop commenting across repos to find out what it was told.

## log
- 2026-11-13T20:19Z created
- 2026-11-13T21:32Z open→doing — claimed by claude (45f7aa02-18ab-49eb-8c25-6305d5317ae6)
- 2026-11-13T21:53Z doing→done — verify exit 0 @ f8c333c+4

## comments
- 2026-11-13T21:53Z [claude (45f7aa02-18ab-49eb-8c25-6305d5317ae6)] Landed in 2b53116, in one commit with mw-n0c0477 — both rewrite what `asks` prints.
  
  `addressed::Answer` now carries `said`: the answering task's last comment, or its handoff when it has no comment. It is filled by the same union read that finds the answer, so the words come from the store the answer lives in with no second lookup.
  - `show <ask>`: under the `ask: → … · answered-by <gid> (<status>)` line, a heading (`<date> [<author>]`, or `handoff`) and the text, each line led by `  | `, sanitized, cut at the 4KB excerpt cap with the bytes left and the gid named. An answering task that has written nothing says so.
  - `asks`: one line under an ask-out row — heading and text, line breaks folded, cut at 240 characters. Only asks out: for an ask in, the answering task is this repo's own and its words are already here.
  - `--json`: `answered_by.said` = {from, date, author, text}, text whole, on show and on both directions of asks. `ready --json` and `prime --json` keep the bare {gid, status}; they are the gated digests.
  
  One Done clause has no case to implement: "a sibling that is unregistered or unreadable prints the answered-by line as now and says the text could not be read." An answer is only ever discovered by reading the store it lives in, so when that store cannot be read there is no answered-by line to put text under. The branch that exists instead is the answering task that says nothing. DESIGN's show row states this.
  
  The last comment only, not the last three: the answerer's latest word is what the asker acts on, and `show` in the sibling store has the rest.
