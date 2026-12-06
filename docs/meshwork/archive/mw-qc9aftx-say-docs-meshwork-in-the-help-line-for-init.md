---
id: mw-qc9aftx
title: Say docs/meshwork/ in the help line for init
parent: mw-n4csnfp
category: core/cli
seq: 60
verify: lacks src/cli/mod.rs /Create the meshwork\/ store/
docs:
  - docs/DESIGN-meshwork.md#6-cli-surface-complete-for-v1--anything-not-here-is-a-non-goal
status: done
created: 2026-12-06T14:04Z
---
`meshwork --help` and `meshwork init --help` say "Create the meshwork/
store in the current git repo". `init` writes `docs/meshwork/`. Found while
checking the skill's description, which carried the same old path.

Done: the help line names `docs/meshwork/`. No transcript in the README
shows it.

## log
- 2026-12-06T14:04Z created
- 2026-12-06T14:04Z open→doing — claimed by claude (1142fc3e-6f75-4b80-b1dc-62747e75263d)
- 2026-12-06T14:12Z doing→done — verify exit 0 @ 087a2a8+29
