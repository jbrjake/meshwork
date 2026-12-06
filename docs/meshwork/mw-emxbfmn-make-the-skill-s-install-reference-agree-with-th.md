---
id: mw-emxbfmn
title: Make the skill's install reference agree with the README on cargo install
parent: mw-2xxacs1
category: docs/skill
seq: 360
verify: lacks .claude/skills/meshwork/references/install.md /never installs globally/
docs: [docs/pending/REVIEW-v0.6.0.md#sloppy, .claude/skills/meshwork/references/install.md]
status: open
created: 2026-12-06T16:49Z
---
Finding 24. `README.md:652` says building from source works with `cargo install --git …`; `references/install.md:6-7` says the binary never installs globally, no `cargo install`. The verify takes the README as the one that stands, since it is the director's; if the reference is the one that stands, the change is his to the README and this task's verify changes with it.

## log
- 2026-12-06T16:49Z created
