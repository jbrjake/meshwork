---
id: mw-b721eph
title: "Move the pin only when the fetched binary is in the cache, in the plugin hook"
parent: mw-sk392hz
category: plugin/hook
seq: 150
verify: run cargo test e2e::plugin_upgrade_failed_move_changes_nothing
docs:
  - docs/archive/REVIEW-v0.6.0.md#logic
status: done
created: 2026-12-06T16:49Z
---
Finding 12. `hooks/session-start.sh:87-88`: `mkdir -p … && mv -f …` is unchecked and `changed="$changed binary"` runs on the next line whatever happened. With `~/.meshwork` unwritable or the disk full, the hook prints `this project is now at <tag> — fetched the binary`, rewrites the pin, and every verb in the project is broken. A failed move is a failed fetch: it says so and changes nothing.

## log
- 2026-12-06T16:49Z created
- 2026-12-07T03:21Z open→doing — claimed by claude (ae66bf90-bff6-4526-9bdc-0c6d0a8b22ac)
- 2026-12-07T03:24Z doing→done — verify exit 0 @ d4c9390+22
