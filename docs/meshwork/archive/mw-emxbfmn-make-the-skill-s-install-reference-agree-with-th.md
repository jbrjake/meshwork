---
id: mw-emxbfmn
title: Make the skill's install reference agree with the README on cargo install
parent: mw-2xxacs1
category: docs/skill
seq: 360
verify: lacks .claude/skills/meshwork/references/install.md /never installs globally/
docs: [docs/archive/REVIEW-v0.6.0.md#sloppy, .claude/skills/meshwork/references/install.md]
status: done
created: 2026-12-06T16:49Z
---
Finding 24. `README.md:652` says building from source works with `cargo install --git …`; `references/install.md:6-7` says the binary never installs globally, no `cargo install`. The verify takes the README as the one that stands, since it is the director's; if the reference is the one that stands, the change is his to the README and this task's verify changes with it.

## log
- 2026-12-06T16:49Z created
- 2026-12-07T16:52Z open→doing — claimed by claude (0556ebc0-2c54-42f1-a0c9-a06a664fc481)
- 2026-12-07T16:56Z doing→done — verify exit 0 @ a88f8c3+27
