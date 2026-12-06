---
id: mw-spgxk91
title: "Rewrite the docs link itself when lint --fix repoints a sibling path, once"
parent: mw-sk392hz
category: core/lint
seq: 270
verify: run cargo test e2e::fix_rewrites_the_docs_link_once
docs:
  - docs/pending/REVIEW-v0.6.0.md#logic
status: open
created: 2026-12-06T16:49Z
---
Finding 18, one reproduction. `src/cli/lint_fix.rs:400` runs `text.replacen("- {old}", …, 1)` over the whole file. With `docs: [../other/docs/DESIGN.md]` or a quoted item the frontmatter is untouched and a body bullet that starts with the same path is rewritten; each further run reports the file fixed again and appends another log line.

## log
- 2026-12-06T16:49Z created
