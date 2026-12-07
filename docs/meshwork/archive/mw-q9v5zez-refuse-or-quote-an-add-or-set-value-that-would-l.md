---
id: mw-q9v5zez
title: Refuse or quote an add or set value that would leave the file unparseable
parent: mw-2xxacs1
category: core/edit
seq: 340
verify: run cargo test e2e::add_refuses_a_value_that_breaks_the_file
docs:
  - docs/archive/REVIEW-v0.6.0.md#sloppy
status: done
created: 2026-12-06T16:49Z
---
Finding 22, one reproduction. `--docs "a: b"` and `--docs "[x]"` are written raw (`src/cli/add.rs:265`; `append_block_item` at `src/edit.rs:230` for `set --docs`); `--label "a]b"` and `--needs "other#x]y"` break the flow list (`src/write.rs:30-46` quotes neither `]` nor `}`). Each exits 0 and lint then reports a parse error.

Beside it, in `add --batch`: a body that names the log section's heading anywhere, even in backticked prose, gets no log section and no created entry (`src/cli/add_batch.rs:347`); the first filing of this very task and of the unclosed-fence one lost theirs that way. And a batch document may set `waived:`, `github:`, `claimed-by:` and `created:`, which no flag sets.

## log
- 2026-12-06T16:49Z created
- 2026-12-07T16:32Z open→doing — claimed by claude (0556ebc0-2c54-42f1-a0c9-a06a664fc481)
- 2026-12-07T16:48Z doing→done — verify exit 0 @ 7d60ccc+28

## comments
- 2026-12-07T16:48Z [claude (0556ebc0-2c54-42f1-a0c9-a06a664fc481)] The body's last sentence is left as it is: a batch document is a whole task document, so status, created, claimed-by, waived and github are keys it may carry by design (add_batch_keys normalises several of them). Whether a batch should refuse any of them is the director's to say; nothing here changes it.
