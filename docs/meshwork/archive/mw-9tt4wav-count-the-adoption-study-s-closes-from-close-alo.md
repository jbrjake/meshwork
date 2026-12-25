---
id: mw-9tt4wav
title: "Count the adoption study's closes from close alone, and fix its two per-session rows"
parent: mw-vzd5c00
category: analysis
seq: 80
verify: "all(lacks scripts/survey/telemetry.py DONE.findall, lacks scripts/survey/features.py /findall\\(r.{2}done/, lacks scripts/survey/versions.py /per 100 sessions.*len\\(used\\)/, lacks scripts/survey/versions.py /runs per session.*len\\(used\\)/)"
docs: [docs/archive/FIELD-STUDY-adoption-by-version.md, scripts/survey/README.md]
status: done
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
- 2026-12-25T17:28Z open→doing — claimed by claude (7eda1ecb-7a51-4c63-93fb-c41f980dc8a5)
- 2026-12-25T17:42Z doing→done — verify exit 0 @ dae6418+1

## comments
- 2026-12-25T17:42Z [claude (7eda1ecb-7a51-4c63-93fb-c41f980dc8a5)] All four parts of the done-when are built. The work directory the studies were written from was still on this machine with its index of 2,314 sessions, so both builds below are over the same sessions.
  
  **The counter.** `scripts/survey/common.py` has it once (`closes`), and `telemetry.py` and `features.py` both call it: a close is counted only in the output of a command that ran `close`, from the line `close` prints (`<id> <from>→done (verify exit 0)` or `(waived: …)`, the same shape at every tag from v0.2.0), from `"closed": true` under `--json`, and from the tally. Checked on a made-up transcript of eight commands with four closes in it: the scripts as published count 5 (three from `show`, `prime` and `log`, less a close piped through `tail` and a `--json` close they missed); these count 4.
  
  **The two rows.** `shell reads of the store, per 100 sessions` and `` `lint` runs per session `` divide by every session, as their labels say.
  
  **The method.** The study's reading notes now say how a close is counted, and that "per task closed" is over the sessions that closed a task: 21% of sessions on 0.5 and 34% on 0.6 are in neither number.
  
  **What moved.** A build with the scripts as they were is byte-identical to the published `telemetry.json`, `versions.json` and `features.json`, so every difference is the fix. 665 of the 2,314 sessions lost closes and none gained: 6,217 closes in all became 4,984. On 0.5 and 0.6 the sessions that closed a task are 79% and 66% (from 86% and 73%), and the median session closes 2 and 1 (from 3 and 2). A closed task takes 55 requests on 0.5 and 68 on 0.6 (from 46 and 64) and 10.9 tracker commands against 13.5 (from 8.9 and 12.2). The study's third finding stands, smaller: 0.6 costs 24% more requests per closed task where it said 39%. One sentence did not survive: the tracker's commands per close rose in step with requests, not faster. The relabelled rows moved most where few sessions used the tracker: shell reads per 100 sessions are 72 before a store and 131 on 0.2 (from 538 and 425), and `lint` runs per session 0.3 and 0.4 (from 2.0 and 1.2).
  
  **The documents.** `FIELD-STUDY-adoption-by-version.md`: 27 table rows replaced, and every row of the rebuilt `report`, `models`, `pairs` and `weight` output is in it verbatim (112 rows checked); five sentences that quoted moved figures corrected. §6 is read from the live stores and was not rebuilt. `CASE-STUDY-sessions-on-0.6.md`: two sentences (`13.5 … where it took 10.9`, `added 2.6 tracker commands to every closed task`). `features.py report` did not change by a line, and of `telemetry.py report` four lines moved, none of them quoted in the case study.
  
  **Not verified.** The case study says eleven sessions that "closed three or more tasks" were read. The batch file lists twelve; under the corrected count eleven of them closed three or more and one closed two. Which eleven were read is not recorded, so the sentence is left as it was.
