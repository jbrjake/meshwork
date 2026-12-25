---
id: mw-9tt4wav
title: "Count the adoption study's closes from close alone, and fix its two per-session rows"
parent: mw-vzd5c00
category: analysis
seq: 80
verify: "all(lacks scripts/survey/telemetry.py DONE.findall, lacks scripts/survey/features.py /findall\\(r.{2}done/, lacks scripts/survey/versions.py /per 100 sessions.*len\\(used\\)/, lacks scripts/survey/versions.py /runs per session.*len\\(used\\)/)"
docs: [docs/archive/FIELD-STUDY-adoption-by-version.md, scripts/survey/README.md]
status: open
created: 2026-12-25T15:20Z
---
Three counts under `docs/archive/FIELD-STUDY-adoption-by-version.md` are not
what their rows say.

1. **Tasks closed** is every `→done` in any tracker command's output
   (`DONE.findall(body)`, scripts/survey/telemetry.py:72; the same in
   scripts/survey/features.py:101). `show` of a done task prints its log line
   (`- … doing→done — verify exit 0`), so a session that only reads a closed
   task counts as closing one. Every "per task closed" row and "sessions that
   closed a task" rest on it, the headline included: "64 requests per task
   closed against 46".
2. **Two "per session" rows divide by the sessions that ran a tracker command**
   (scripts/survey/versions.py:193, `shell reads of the store, per 100
   sessions`, and :216, `lint runs per session`): each ends `/ len(used)`. On
   the published table `pre` reads 538 where per 100 sessions is 72 (60
   sessions, 8 using), and `0.2` reads 425 where it is 131.
3. **"Per task closed" sums cost over closing sessions only**
   (scripts/survey/versions.py:176, :212-215). Sessions that closed nothing
   leave the numerator: 14% of sessions on 0.5 and 27% on 0.6, so that
   comparison is not like for like, and the study does not say so.

How far the first moves the numbers is not measured: that takes a run over the
transcript archive.

**Done when** a close is counted from `close`'s own line, or its `this session:
N filed, M closed` tally, and from no other verb's output; the two rows divide
by what their labels name, or are relabelled; the third is stated in the
study's method; and the study and the case study of sessions on 0.6 are
regenerated from the archive, with what moved said in one paragraph.

## log
- 2026-12-25T15:20Z created
