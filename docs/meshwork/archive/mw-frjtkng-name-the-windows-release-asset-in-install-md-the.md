---
id: mw-frjtkng
title: Name the Windows release asset in install.md — the hook fetches none for it
parent: mw-n4csnfp
category: skill
seq: 40
verify: contains .claude/skills/meshwork/references/install.md x86_64-pc-windows-msvc
docs:
  - CLAUDE.md#the-rest-of-the-tree
status: done
created: 2026-12-06T14:04Z
---
`.github/workflows/release.yml` builds four binaries. The fourth,
`x86_64-pc-windows-msvc`, ships as a `.zip`; the other three as `.tar.gz`.
`hooks/session-start.sh` fetches for Darwin arm64 and the two Linux targets
and says `no release binary for …` on anything else.

`references/install.md` lists the three `.tar.gz` targets for the first
fetch by hand and says nothing of the fourth, while the v0.6.0 notes say
"On Windows, fetch the binary by hand" and send the reader to the skill.

Done: install.md names the Windows asset and that the hook does not fetch
it. Only what the workflow and the hook show: nothing here ran on Windows.

## log
- 2026-12-06T14:04Z created
- 2026-12-06T14:04Z open→doing — claimed by claude (1142fc3e-6f75-4b80-b1dc-62747e75263d)
- 2026-12-06T14:12Z doing→done — verify exit 0 @ 087a2a8+29
