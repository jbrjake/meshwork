---
id: mw-zg81nwf
title: "Clean up docs/ — keep the current documents at its root, archive the history, deslop what stays"
category: meta/docs
seq: 40
verify: children done
docs:
  - docs/CLAUDE-BASELINE.md#documentation
status: done
created: 2026-12-05T18:33Z
---

The director, 2026-12-05: "we need to clean up our docs directory. what really
needs to be in the root, because it's important and kept current, versus what
should go in a vault, or errata, or something. and for the ones that do stay,
like format, they need to be deslopped. google to understand characteristics
of ai slop in december 2026 to excise them well before deslopping." And:
"obviously the meshwork task dir needs to stay".

The triage rule: a document stays at the root of `docs/` while something live
reads it by path: the gate, the code, CLAUDE.md's doc map, the README, a live
task's verify, or a ruling the director has yet to make. The rest is history
and moves to `docs/archive/` as a pure rename with a line in its index.

Stays: `DESIGN-meshwork.md`, `REQUIREMENTS-meshwork.md`, `TRACE.md`,
`PLAN-meshwork-build.md`, `CLAUDE-BASELINE.md`, `portfolios.md`,
`PLAN-demo-notes.md`, `reveal-prep.md`, `bench-startup.md`, `release-notes/`,
`meshwork/`.

Stays until a named event, then archives:
- the five prioritization files (`PROPOSAL-prioritization*.md`,
  `SPIKE-prioritization-rubric.md`, `cost-baseline.md`,
  `setup-cost-matrix.md`): until the two questions held on the rank tasks are
  answered.
- `PROPOSAL-citation-pins.md`: until it is ruled.
- `CASE-STUDY-sessions-on-0.5.md`: until the task built from its §3.8 and §6.3
  closes.

Deslop covers `FORMAT.md`, `DESIGN-meshwork.md`, `REQUIREMENTS-meshwork.md`,
the two plans, `reveal-prep.md` and `bench-startup.md`. It leaves the README,
`portfolios.md`, `CLAUDE-BASELINE.md`, the release notes and every document
waiting on a ruling. The rubric and its sources are a comment on this task.

## log
- 2026-12-05T18:33Z created
- 2026-12-05T18:49Z open→done — verify exit 0 @ 13c7fca+42
- 2026-12-05T18:57Z done→open
- 2026-12-05T19:09Z open→done — verify exit 0 @ 13c7fca+61
- 2026-12-05T19:18Z done→open
- 2026-12-05T19:22Z open→done — verify exit 0 @ 13c7fca+63

## comments
- 2026-12-05T18:39Z [claude (f336fb25-621f-44d2-9915-49904302cd1d)] Deslop rubric, from sources fetched and read in the raw on 2026-12-05.
  
  What the sources say now:
  - The 2025 tells have faded. Wikipedia's "Signs of AI writing" files em-dash overuse (2022 to September 2026), promotional language, section summaries and the "delve" vocabulary under historical indicators. Graphite's "AI Tells" (2026-09-16; 10,000 human and 90,000 model articles) measures Claude Opus 5 at about the human em-dash rate and GPT-6 at one-eighth of it.
  - The current tells are structural. Definition by contrast ("not X but Y", "rather than merely", "less like a _ and more like"); flagging importance ("matters because", "the point"); extremes ("single most", "every single"); adjectives that rate without describing ("deliberate", "measured", "steady", "quietly"); a benefit promised with no tradeoff ("without losing"); and mannered prose, a metaphor where the direct statement would do. Anaconda's "Deslopping AI, Part 2: Prose" (2026-10-15) adds announcements, triplets, restatements, runs of short choppy sentences, tidy closers and formatting as effort.
  - The test that holds is substance. SlopDetector's deletion test: remove the sentence, and if the paragraph loses no fact the sentence was filler. Wikipedia: "Please do not merely treat these signs as the problems to be fixed."
  
  What that means in these documents. Measured before the pass, for FORMAT, DESIGN and REQUIREMENTS in that order: dashes per 1,000 words 17, 21, 13; "X, never Y" tails 28, 46, 17; "X, not Y" 22, 31, 11.
  1. Cut a tail that restates its sentence as a slogan: "one contract, one number", "normative, not furniture", "a claim, never a lock".
  2. Keep "X, never Y" when Y is a rule a reader must follow. Say it as a plain rule when the contrast is only emphasis.
  3. Replace the house words where they carry nothing: loud, silently, exactly, simply, honest, quietly, deliberate, load-bearing.
  4. Cut a sentence that repeats the one before it, and an opener that announces what follows.
  5. Cut edit history: "no longer", "decided before", was and now.
  6. Leave alone: code, SQL, tables of names, headings and anchors, MW ids and their MUST words, task ids, quoted rulings, anything a test asserts on.
  7. Do not flatten. Technical prose may keep a long sentence and a dash that defines a term. The pass is over when each sentence left carries a fact.
  
  Sources:
  - https://en.wikipedia.org/wiki/Wikipedia:Signs_of_AI_writing (wikitext, action=raw)
  - https://graphite.io/five-percent/research/ai-tells
  - https://www.anaconda.com/blog/deslopping-ai-prose
  - https://slopdetector.org/blog/signs-of-ai-writing
  - https://arxiv.org/abs/2611.08704
