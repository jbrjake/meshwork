---
id: mw-8753f6w
title: "Bring the help text of set, add --verify, lint --fix, block and --docs up to what the verbs take"
parent: mw-2xxacs1
category: core/cli
seq: 290
verify: run cargo test e2e::help_names_what_each_verb_takes
docs:
  - docs/pending/REVIEW-v0.6.0.md#sloppy
status: done
created: 2026-12-06T16:49Z
---
Finding 20. `set`'s one-line summary names `--seq, --docs, --handoff` of twelve flags. `add --verify` lists `exists`/`absent`/`contains`/ `run cargo …` with a stray space and without `lacks` or `children done`. `lint --fix` describes duplicate keys and duplicate ids only. `block` with no flag reports `--reason` as required and hides `--director`. `--docs` spells its link `path#§-anchor`.

## log
- 2026-12-06T16:49Z created
- 2026-12-07T16:21Z open→doing — claimed by claude (0556ebc0-2c54-42f1-a0c9-a06a664fc481)
- 2026-12-07T16:26Z doing→done — verify exit 0 @ c55b8d8+26
