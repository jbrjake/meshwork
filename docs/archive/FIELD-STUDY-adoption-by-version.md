# Field study — what changed as repos adopted each meshwork release

**Status: a measurement, taken 2026-12-24.** Source: an archive of Claude Code session transcripts,
2,314 sessions with at least one human prompt, 2026-08-02 → 2026-12-24. 1,862 of them ran in the
sixteen repos that adopted meshwork, and each is counted against the release line its repo had
pinned when the session started. Other projects appear only as counts under a letter; no project,
task, file or domain is named. Every table below is printed by `scripts/survey/versions.py`; §8 is
how to run it again.

The README's `numbers` section measured two repos before meshwork and just after. This document
carries the same measures forward across every release line since, and adds what the later
studies counted: `FIELD-STUDY-session-transcripts.md` for 0.4 and `CASE-STUDY-sessions-on-0.5.md`
for 0.5. `../pending/CASE-STUDY-sessions-on-0.6.md` reads the 0.6 sessions closely and proposes
what to change.

**The one-paragraph version.** Four things moved, and they did not all move the same way.
(1) The mechanics were fixed by 0.5 and have held: `--help` probes fell from 5.0% of commands on
0.4 to 2.0% on 0.6, commands ending in an error from 3.5% to 1.4%, verbs that do not exist from
3.5 per thousand commands to 0.4. (2) On 0.6 the director types half as much: 64% of sessions
that open with the standard prompt ran on it alone, against 37% on 0.5; later prompts per session
fell from 1.70 to 0.90; a wrap-up prompt arrives in 5% of sessions, down from 28%. The same holds
with the model held constant and in four of seven repos taken one at a time. (3) A closed task
costs more on 0.6: 68 requests per task closed against 55, and 13.5 tracker commands against 10.9.
(4) The tracker's own share of context tripled between 0.2 and 0.5 and has stayed there: 6.7% of
everything a session re-submits is tracker content, against 2.8% on 0.2. The README measured the
TODO.md regime at 9.5–10.6% and the first meshwork sessions at 2.1–2.8%, so more than half of
that saving has been given back. Two thirds of the bytes
are the output of tracker commands, and `show` alone is 46% of that output.

---

## 1. What was measured

**A session's line.** A repo's `.meshwork-version` history, read from git, gives the release it had
pinned at each moment. A session belongs to the line pinned when it started: `0.2` … `0.6`. No
session in the archive started on 0.1. `pre` is a session in a repo that later adopted meshwork,
started before that repo had a pin or a store. This checkout builds from source and is left out,
as are sessions in repos that never adopted and sessions still running when the index was built.

**What `pre` is not.** The README's "without meshwork" tables measured sessions that kept a
TODO.md and a HANDOFF.md. Those sessions predate the archive: two sessions in it started before
2026-08-07. The sixty `pre` sessions here are later adopters before their first store, and most
kept no worklist at all. They show what a session looks like with no tracker, not what it cost to
keep one in markdown. For that comparison the README's own figures stand, and they are quoted
beside the tables where they apply.

**Small columns.** `0.2` is 26 sessions in two repos and `0.3` is 19 in four. They are shown for
continuity; the comparisons that carry weight are 0.4 (404 sessions), 0.5 (954) and 0.6 (399).

**What else changed.** A release never arrives alone. The model most sessions ran changed between
lines, the repos on each line differ, and the work in December is not the work in September. §3
holds the model constant and §4 holds the repo constant. Neither holds the work constant.

## 2. Every line

1862 sessions of 16 adopting repos; lines: pre 60, 0.2 26, 0.3 19, 0.4 404, 0.5 954, 0.6 399

### Corpus

| | pre | 0.2 | 0.3 | 0.4 | 0.5 | 0.6 |
|---|---:|---:|---:|---:|---:|---:|
| sessions | 60 | 26 | 19 | 404 | 954 | 399 |
| repos | 8 | 2 | 4 | 7 | 12 | 12 |
| from → to | 08-20 → 12-11 | 08-11 → 08-28 | 08-18 → 09-01 | 08-28 → 10-22 | 09-23 → 12-24 | 12-07 → 12-24 |
| the model most sessions ran | claude-opus-5 (70%) | claude-opus-5 (73%) | claude-fable-5 (74%) | claude-opus-5 (59%) | claude-opus-5-5 (71%) | claude-opus-5-5 (55%) |
| sessions that ran a tracker command | 8 (13%) | 8 (31%) | 18 (95%) | 380 (94%) | 907 (95%) | 369 (92%) |
| tracker commands | 156 | 113 | 311 | 11319 | 33885 | 11594 |
| tracker commands per session, median | 14 | 11 | 14 | 28 | 31 | 30 |
| tracker share of all tool calls | 13.1% | 11.8% | 14.2% | 14.6% | 13.6% | 14.4% |

### Mechanics

| | pre | 0.2 | 0.3 | 0.4 | 0.5 | 0.6 |
|---|---:|---:|---:|---:|---:|---:|
| `--help` probes, share of commands | 14.1% | 0.9% | 6.1% | 5.0% | 1.7% | 2.0% |
| commands ending in an error | 1.9% | 7.1% | 4.2% | 3.5% | 2.1% | 1.4% |
| verbs that do not exist, per 1,000 commands | 0.0 | 0.0 | 3.2 | 3.5 | 1.9 | 0.4 |
| hand-edits of task files, share of store writes | 18.9% (7) | 61.4% (62) | 17.6% (24) | 18.4% (753) | 5.9% (609) | 8.3% (277) |
| shell reads of the store, per 100 sessions | 72 | 131 | 184 | 303 | 254 | 287 |
| skill loaded, of sessions that used the tracker | 75% | 75% | 33% | 58% | 92% | 91% |
| sessions with a digest injected at start | 2% | 27% | 16% | 28% | 99% | 100% |
| harness todo tool used beside the store, sessions | 18% | 4% | 0% | 24% | 2% | 0% |
| `start` per `close` | 1.50 | 0.82 | 0.75 | 0.36 | 0.77 | 1.11 |
| `show --docs` per `start` | 0.11 | 0.00 | 0.06 | 0.01 | 0.00 | 0.26 |
| sessions that wrote a handoff | 25% | 62% | 78% | 72% | 72% | 57% |
| sessions that piped a tracker command through `tail` or `head` | 88% | 88% | 94% | 100% | 100% | 99% |

### What the director typed

| | pre | 0.2 | 0.3 | 0.4 | 0.5 | 0.6 |
|---|---:|---:|---:|---:|---:|---:|
| opener sessions | 14 | 0 | 0 | 103 | 808 | 281 |
| …ran on the opening prompt alone | 29% | – | – | 39% | 37% | 64% |
| …later prompts per session, mean | 2.57 | – | – | 3.20 | 1.70 | 0.90 |
| …got a wrap-up prompt | 14% | – | – | 13% | 28% | 5% |
| …context at the first wrap-up prompt, median | 725.9K | – | – | 357.2K | 483.3K | 693.4K |
| …got a heated prompt | 21% | – | – | 31% | 15% | 8% |
| sessions with a question-tool call | 47% | 12% | 32% | 6% | 17% | 33% |

### Throughput and tokens

| | pre | 0.2 | 0.3 | 0.4 | 0.5 | 0.6 |
|---|---:|---:|---:|---:|---:|---:|
| sessions that closed a task | 2% | 15% | 74% | 79% | 79% | 66% |
| tasks closed per session, median / p90 | 0 / 0 | 0 / 1 | 1 / 2 | 2 / 6 | 2 / 7 | 1 / 5 |
| peak context, median | 310.8K | 320.1K | 253.8K | 355.4K | 463.0K | 405.4K |
| requests per session, median | 169 | 173 | 90 | 160 | 181 | 147 |
| fresh tokens per session, median | 510.4K | 566.6K | 381.9K | 509.3K | 676.8K | 608.2K |
| fresh tokens per task closed | 93.9K | 225.0K | 337.0K | 195.3K | 197.9K | 312.8K |
| requests per task closed | 26 | 39 | 94 | 59 | 55 | 68 |
| tracker commands per task closed | 8.3 | 7.1 | 14.9 | 9.8 | 10.9 | 13.5 |
| tasks filed per task closed | 0.00 | 0.50 | 1.68 | 1.12 | 1.01 | 1.03 |
| `lint` runs per session | 0.3 | 0.4 | 2.2 | 2.0 | 2.4 | 2.7 |

### Busywork

| | pre | 0.2 | 0.3 | 0.4 | 0.5 | 0.6 |
|---|---:|---:|---:|---:|---:|---:|
| session-start tracker read, median bytes | 0 | 7114 | 3884 | 9193 | 20940 | 20140 |
| injected digest, median bytes | 2265 | 4776 | 2579 | 4540 | 5501 | 5337 |
| skill loads per session that loaded it, median | 1 | 1 | 1 | 1 | 1 | 1 |
| skill text loaded per session, median bytes | 8254 | 4097 | 7920 | 7857 | 7747 | 7888 |
| busywork counted once, share of session content | 6.4% | 11.6% | 14.2% | 11.8% | 17.2% | 16.4% |
| busywork counted once, median tokens | 5.9K | 12.2K | 9.7K | 17.3K | 25.9K | 28.3K |
| busywork compounded, share of what sessions re-submit | 2.4% | 2.8% | 2.4% | 4.3% | 6.5% | 6.7% |
| busywork compounded, median tokens | 340.7K | 814.2K | 451.6K | 1.38M | 2.86M | 2.54M |

**Reading notes.**

- *Opener sessions* open with the director's standard prompt, "continue work, documenting and
  committing as you go…". Every later prompt in one is a correction, an answer or new work, so
  "ran on the opening prompt alone" is the share of sessions the store and the digest carried
  without him. Too few sessions on 0.2 and 0.3 opened that way to count.
- *A wrap-up prompt* tells the session to stop taking tasks and hand off. *A heated prompt* is
  one with capitals, repeated punctuation or profanity, by `scripts/mine_sessions.py`'s test.
- *Tasks closed* counts what `close` prints when it closes, in the output of a `close` and of no
  other verb: its own line (`<id> doing→done (verify exit 0)`, or `(waived: …)`), `"closed": true`
  under `--json`, and the tally. Agents pipe `close` through `tail` in 99% of sessions, and on 0.6
  the tally is the last line, so without it the count reads low. A task's log line reads `→done`
  too, so `show` of a closed task prints one and is not counted.
- *Per task closed* divides the tokens, requests, commands and filings of the sessions that closed
  a task by the tasks those sessions closed. A session that closed nothing is in neither number:
  21% of sessions on 0.5 and 34% on 0.6, so each line's figure is over a different share of its
  sessions.
- *Fresh tokens* are input, cache-creation and output tokens, as `scripts/mine_cost.py` counts
  them. *Requests per task closed* is the same question asked without the model's token
  accounting in it.
- *Busywork* is `scripts/busywork-tokens.py`'s measure, unchanged from the README: every
  tracker-related byte a session put in context, counted once, then weighted by the number of
  later requests that re-submitted it. The rule counts the whole meshwork surface, so it errs
  against the tool. The README's figures for the two repos it measured were 26.6% and 30.1% of
  session content before meshwork and 7.0% and 10.5% after, and compounded 10.6% and 9.5% before,
  2.1% and 2.8% after. The `0.2` column here, 26 sessions of the same period, reads 11.6% and
  2.8%.
- *The session-start tracker read* is what a session reads about its tracker before its sixth
  tool call: the injected digest and the first `show`, `asks` or file reads. The README measured
  116,119 and 96,155 bytes of TODO.md and HANDOFF.md there, and 3,762 and 4,023 bytes of digest
  just after migration.

## 3. The same model on both lines

One model ran most sessions on 0.5 and on 0.6. Splitting each line by model shows whether the
change on 0.6 is the release or the model.

### 0.5, by model

| | claude-opus-5-5 | claude-fable-5-1 | claude-mythos-5-2 | claude-fable-5-2 | claude-mythos-5-1 |
|---|---:|---:|---:|---:|---:|
| sessions | 676 | 90 | 67 | 57 | 40 |
| repos | 12 | 6 | 5 | 2 | 4 |
| …ran on the opening prompt alone | 33% | 42% | 64% | 44% | 41% |
| …later prompts per session, mean | 1.96 | 1.14 | 0.79 | 1.22 | 1.05 |
| …got a wrap-up prompt | 32% | 31% | 6% | 15% | 26% |
| tasks closed per session, median / p90 | 3 / 8 | 1 / 4 | 1 / 3 | 1 / 3 | 2 / 7 |
| requests per session, median | 211 | 75 | 102 | 175 | 81 |
| fresh tokens per task closed | 182.3K | 239.6K | 220.8K | 500.9K | 238.0K |
| requests per task closed | 56 | 44 | 48 | 107 | 38 |
| tracker commands per task closed | 10.7 | 11.6 | 11.1 | 14.7 | 9.9 |
| tasks filed per task closed | 1.02 | 0.82 | 0.85 | 1.28 | 0.98 |
| `lint` runs per session | 2.4 | 2.3 | 2.1 | 2.2 | 2.9 |
| busywork compounded, share of what sessions re-submit | 6.8% | 5.4% | 6.2% | 3.6% | 5.6% |

### 0.6, by model

| | claude-opus-5-5 | claude-mythos-5-2 | claude-opus-5-6 |
|---|---:|---:|---:|
| sessions | 219 | 89 | 85 |
| repos | 10 | 4 | 11 |
| …ran on the opening prompt alone | 62% | 73% | 56% |
| …later prompts per session, mean | 1.05 | 0.66 | 0.92 |
| …got a wrap-up prompt | 3% | 2% | 15% |
| tasks closed per session, median / p90 | 2 / 5 | 1 / 4 | 0 / 5 |
| requests per session, median | 159 | 171 | 94 |
| fresh tokens per task closed | 259.8K | 448.1K | 362.0K |
| requests per task closed | 71 | 86 | 42 |
| tracker commands per task closed | 13.7 | 16.5 | 10.4 |
| tasks filed per task closed | 1.02 | 1.36 | 0.73 |
| `lint` runs per session | 3.1 | 3.4 | 1.1 |
| busywork compounded, share of what sessions re-submit | 6.5% | 5.6% | 9.2% |

With the model held constant the change in what the director typed is as large as in the pooled
table (33% → 62% ran on the opening prompt alone; 32% → 3% got a wrap-up prompt), and so is the
rise in cost per task (56 → 71 requests, 10.7 → 13.7 tracker commands).

## 4. The same repo on both lines

### Each repo with 8 or more sessions on both lines, 0.5 → 0.6

| | sessions | ran on the opening prompt alone | later prompts per session, mean | got a wrap-up prompt | tasks closed per session, median / p90 | requests per task closed | tracker commands per task closed | busywork compounded, share of what sessions re-submit |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| repo-A | 315 → 50 | 32% → 65% | 1.87 → 1.00 | 33% → 8% | 3 / 7 → 3 / 6 | 56 → 66 | 9.0 → 12.7 | 5.2% → 7.0% |
| repo-B | 101 → 8 | 43% → 60% | 1.05 → 0.40 | 24% → 0% | 1 / 3 → 0 / 5 | 86 → 63 | 13.9 → 12.4 | 3.9% → 5.4% |
| repo-C | 68 → 52 | 60% → 86% | 0.53 → 0.24 | 20% → 2% | 2 / 6 → 1 / 4 | 38 → 77 | 10.7 → 15.8 | 7.4% → 5.5% |
| repo-F | 42 → 31 | 50% → 50% | 1.21 → 1.32 | 16% → 4% | 1 / 2 → 0 / 2 | 61 → 109 | 13.4 → 20.4 | 4.6% → 5.8% |
| repo-H | 9 → 11 | 33% → 0% | 2.83 → 1.83 | 33% → 17% | 2 / 11 → 0 / 6 | 49 → 40 | 11.0 → 9.8 | 7.0% → 7.6% |
| repo-J | 163 → 48 | 36% → 53% | 1.97 → 1.18 | 26% → 7% | 3 / 11 → 2 / 7 | 49 → 56 | 12.1 → 13.5 | 7.9% → 7.8% |
| repo-N | 20 → 35 | 36% → 31% | 2.57 → 2.44 | 7% → 6% | 2 / 6 → 1 / 4 | 59 → 139 | 12.7 → 15.2 | 4.3% → 5.2% |

A wrap-up prompt became rarer in all seven. More sessions ran on the opening prompt alone in four,
the same share in one, fewer in two. Requests per task closed rose in five of the seven, and
tracker commands per task closed rose in the same five.

## 5. Where the tracker's bytes come from on 0.6

399 sessions on 0.6; busywork counted once: 14.98M tokens, 37.5K a session

### Busywork by what carried it

| | share | tokens per session |
|---|---:|---:|
| output of tracker commands | 66.5% | 25.0K |
| tracker commands as typed | 17.7% | 6.6K |
| tracker lines inside other output | 5.4% | 2.0K |
| the agent's prose about the tracker | 4.7% | 1.8K |
| the digest injected at session start | 3.6% | 1.4K |
| tracker lines inside other commands | 1.0% | 387 |
| prompts and loaded skill text | 0.5% | 192 |
| other attachments | 0.4% | 140 |
| the agent's reasoning about the tracker | 0.1% | 49 |
| system records | 0.0% | 8 |

### Output of tracker commands, by the first verb of the command

| | commands | share of output | bytes per command | tokens per session |
|---|---:|---:|---:|---:|
| `show` | 1528 | 45.9% | 6096 | 5.8K |
| `start` | 654 | 8.8% | 2744 | 1.1K |
| `q` | 765 | 7.3% | 1937 | 928 |
| `asks` | 263 | 6.7% | 5175 | 852 |
| `search` | 422 | 5.9% | 2822 | 746 |
| `comment` | 916 | 3.6% | 808 | 464 |
| `add` | 760 | 3.2% | 847 | 403 |
| `set` | 764 | 2.7% | 706 | 338 |
| `portfolio q` | 245 | 2.5% | 2038 | 312 |
| `lint` | 396 | 2.4% | 1236 | 306 |
| `ready` | 118 | 2.1% | 3570 | 263 |
| `tree` | 63 | 1.8% | 5664 | 223 |
| `close` | 337 | 1.6% | 978 | 206 |
| `portfolio search` | 63 | 1.6% | 5190 | 204 |

"Output of tracker commands" is the output of every command that names the tracker, which
includes the commit of the store and whatever that repo's commit hook prints. The second table
covers only commands that run a tracker verb, and credits a command's whole output to its first
verb: a `start` runs the task's check, so a test run's output is counted under it.

## 6. The stores

What the sixteen stores hold today, by the line their repo had pinned when each task was filed.
`pre` here is a task filed before the repo's first pin: imported from a TODO.md, or filed in the
days before the pin was committed.

7879 tasks in 16 stores

### The stores, by the line a task was filed on

| | pre | 0.1 | 0.2 | 0.3 | 0.4 | 0.5 | 0.6 |
|---|---:|---:|---:|---:|---:|---:|---:|
| tasks filed | 676 | 62 | 247 | 85 | 1496 | 3933 | 1380 |
| …carrying a `verify:` | 56% | 100% | 99% | 95% | 100% | 100% | 100% |
| …with a dependency edge | 15% | 2% | 6% | 40% | 18% | 23% | 23% |
| …under a parent or filed from another task | 22% | 23% | 13% | 15% | 58% | 56% | 63% |
| …addressed to another repo | 2.4% | 0.0% | 0.4% | 2.4% | 18.4% | 14.1% | 13.6% |
| …done by now | 73% | 74% | 72% | 72% | 85% | 84% | 63% |
| …dropped | 1% | 11% | 4% | 2% | 2% | 3% | 1% |
| …closed with a waiver, of done | 1.6% | 0.0% | 1.1% | 1.6% | 2.3% | 1.6% | 0.8% |

## 7. What the numbers say

**The mechanics are done.** The fixes that followed the 0.4 field study show in the 0.5 column and
nothing has slipped since. A session on 0.6 almost never types a verb that does not exist, loads
the skill nine times in ten and gets its digest every time. The harness's own todo tool, used
beside the store in a quarter of sessions on 0.4, is gone. Two things did not improve: agents
still read task files with shell tools about three times a session, and hand-edits of task files,
after falling from 18.4% of store writes to 5.9%, are at 8.3%.

**0.6 did what it was built for.** The release set out to cut how often the director has to step
in, and the three measures of that all halved or better. The fall in wrap-up prompts is the
largest single change in the archive: from 28% of opener sessions to 5%, with the context at
which he sends one moving from 483K tokens to 693K. Sessions on 0.6 are also shorter (147
requests against 181) and start their tasks before closing them (1.11 starts per close against
0.77).

**It costs more per task.** A task closed on 0.6 took 68 requests where one on 0.5 took 55, with
the model held constant 71 against 56, and the tracker's part of that grew in step with the rest:
13.5 tracker commands per close against 10.9. The release added work around each task on purpose:
a `start` that names documents, `show --docs` (0.26 per start, from zero), `lint --session` in 72%
of sessions, a question put to the director in a third. What the table cannot say is how much of
the rise is that ceremony and how much is the tasks themselves being larger; tasks filed per task
closed barely moved (1.01 → 1.03), so sessions are not splitting less. A session that ends sooner
also spreads its fixed opening cost over fewer closes.

**The tracker's footprint has grown back to two thirds of what it replaced.** On 0.2 a session re-submitted
2.8% tracker content; on 0.6, 6.7%. The step is at 0.5, when the digest and the skill reached
every session and the session-start read went from 9KB to 21KB. Nothing since has taken bytes
back out. §5 says where they are: not the digest (3.6% of flat bytes) and not the skill (under
1%), but the output of commands, and `show` first: 1,528 calls at 6.1KB each. The case study's
sessions trim that output by hand with `head`, `sed` and `cut` in nearly every call.

**The stores carry more structure.** Every task since 0.4 carries a `verify:`. The share that sits
under a parent or was filed from another task went from 13% on 0.2 to 63% on 0.6, and a waiver
closes fewer than one task in a hundred.

**Limits.** 0.6 is seventeen days of sessions. The repo mix is uneven: one repo holds a third of
the 0.5 sessions. A task is whatever a session filed, so "per task closed" moves with how work is
cut. Heat and wrap-up prompts are found by pattern. A release is credited with everything that
changed while it was pinned, including the plugin's skill text, which a session loads at the
plugin's version, not the pin's.

## 8. How to run it again

    export SURVEY_WORK=<a directory outside the repo>
    python3 -I scripts/survey/union.py <dir> <archive>/projects ~/.claude/projects [<older archive>/projects]
    export CLAUDE_PROJECTS=<dir>

    python3 -I scripts/survey/index.py --era v0.6       # every session once
    python3 -I scripts/survey/telemetry.py build        # per-session tracker counts
    python3 -I scripts/survey/versions.py build         # busywork, tokens, the session-start read
    python3 -I scripts/survey/versions.py report        # §2
    python3 -I scripts/survey/versions.py models        # §3
    python3 -I scripts/survey/versions.py pairs         # §4
    python3 -I scripts/survey/versions.py weight        # §5
    python3 -I scripts/survey/versions.py stores        # §6, read from each store with `q`

The scripts read transcripts and stores and write only under `$SURVEY_WORK`. Repo labels are
assigned when the index is built, from the sibling directories of this checkout.
