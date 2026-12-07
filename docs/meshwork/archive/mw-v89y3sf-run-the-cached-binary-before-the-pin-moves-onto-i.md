---
id: mw-v89y3sf
title: "Run the cached binary before the pin moves onto it, and fetch again when it cannot run"
parent: mw-sk392hz
category: plugin/hook
seq: 160
verify: run cargo test e2e::plugin_upgrade_refetches_a_binary_that_cannot_run
docs: [docs/archive/REVIEW-v0.6.0.md#logic, .claude/skills/meshwork/references/install.md]
status: done
created: 2026-12-06T16:49Z
---
Finding 13. The hook's one test of a binary is `[ -x ]` (`hooks/session-start.sh:67`), so a truncated file in `~/.meshwork/versions/<tag>/` is accepted, the pin moves onto it, and every later session prints only `prime failed`, with no fetch. `references/install.md` pipes `curl … | tar -xz -C "$DEST"` into the cache path, which leaves such a file after an interrupted download; it extracts to a temporary directory and moves the binary in, as the hook does.

## log
- 2026-12-06T16:49Z created
- 2026-12-07T03:24Z open→doing — claimed by claude (ae66bf90-bff6-4526-9bdc-0c6d0a8b22ac)
- 2026-12-07T03:27Z doing→done — verify exit 0 @ f596520+23
