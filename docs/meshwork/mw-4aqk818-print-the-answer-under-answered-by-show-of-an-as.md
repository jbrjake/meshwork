---
id: mw-4aqk818
title: "Print the answer under answered-by — show of an ask, and asks, carry the answering task's last comment or handoff line, read through the registry"
category: capability/asks
seq: 450
verify: run cargo test show_ask_prints_the_answer
docs:
  - docs/CASE-STUDY-sessions-on-0.5.md#62-one-line-at-the-moment-it-matters-text
  - docs/CASE-STUDY-sessions-on-0.5.md#35-asks--the-half-of-the-loop-the-tool-does-not-show
status: open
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
