---
id: mw-paxgxt9
title: "Deslop FORMAT.md — cut the aphorism tails, the house adverbs, the restatements and the edit history, keep every rule"
parent: mw-zg81nwf
category: meta/docs
seq: 60
verify: "all(lacks FORMAT.md /not furniture/, lacks FORMAT.md /one contract, one number/, lacks FORMAT.md /never load-bearing/, lacks FORMAT.md /Three artifacts, three roles/, lacks FORMAT.md /an intent, not an answer/, lacks FORMAT.md /no longer collides/, run cargo test format::)"
docs:
  - FORMAT.md
status: done
created: 2026-12-05T18:38Z
---
The file is normative and third parties implement from it, so the pass changes
manner and no meaning. Every MUST, SHOULD and MAY keeps its force; a
prohibition written "X, never Y" stays when Y is a rule. What goes: tails that
restate the sentence as a slogan, "loud", "silently", "exactly" and "simply"
where they carry nothing, sentences that repeat the one before, and clauses
that narrate how the text came to be. `tests/suite/format.rs` asserts on
phrases of this file; the verify runs it. The rubric is a comment on the parent.

## log
- 2026-12-05T18:38Z created
- 2026-12-05T18:39Z open→doing — claimed by claude (f336fb25-621f-44d2-9915-49904302cd1d)
- 2026-12-05T18:49Z doing→done — verify exit 0 @ 13c7fca+40
