---
id: mw-spgxk91
title: "Rewrite the docs link itself when lint --fix repoints a sibling path, once"
parent: mw-sk392hz
category: core/lint
seq: 270
verify: run cargo test e2e::fix_rewrites_the_docs_link_once
docs:
  - docs/archive/REVIEW-v0.6.0.md#logic
status: done
created: 2026-12-06T16:49Z
---
Finding 18, one reproduction. `src/cli/lint_fix.rs:400` runs `text.replacen("- {old}", …, 1)` over the whole file. With `docs: [../other/docs/DESIGN.md]` or a quoted item the frontmatter is untouched and a body bullet that starts with the same path is rewritten; each further run reports the file fixed again and appends another log line.

## log
- 2026-12-06T16:49Z created
- 2026-12-07T16:14Z open→doing — claimed by claude (0556ebc0-2c54-42f1-a0c9-a06a664fc481)
- 2026-12-07T16:18Z doing→done — verify exit 0 @ 33926a8+24
