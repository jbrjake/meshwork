---
id: mw-g5sma7j
title: Keep the log and comments when set --body replaces a body with an unclosed fence
parent: mw-hj3sx0k
category: core/edit
seq: 40
verify: run cargo test e2e::set_body_keeps_the_tail_past_an_unclosed_fence
docs:
  - docs/archive/REVIEW-v0.6.0.md#critical
status: done
created: 2026-12-06T16:49Z
---
Finding 3. `src/edit.rs:395-397`: `tail_at` looks for an unfenced tail heading, finds none past an unclosed fence, and the file is rewritten as frontmatter plus the new body, dropping the log and comments sections. `add --body` takes the unclosed fence without a word, and verbs that append after it write a second log section at the end of the file. Lint's own advice (`fence-unclosed … close the fence`) leads to the `set --body` that destroys the history. The test holds that the log and comment count are the same before and after.

## log
- 2026-12-06T16:49Z created
- 2026-12-06T17:03Z open→doing — claimed by claude (811097e7-8dbc-4108-a2a5-fb2a51f718c5)
- 2026-12-06T17:07Z doing→done — verify exit 0 @ 2850d5f+28
