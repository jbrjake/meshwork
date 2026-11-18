---
id: rt-up00001
title: Closed in the window — no edge to or from left
status: done
category: engine
verify: "true"
seq: 60
created: 2026-08-05
---
Left's live work waits on right, and nothing of left's links here: an
`upstream` row for `left` with `waited_on` true. Seen from `right`,
left's closures are rows with `waited_on` false — right waits on nobody.

## log
- 2026-08-05 created
- 2026-08-06T10:00Z open→done — verify exit 0 @ 7a7a7a7
