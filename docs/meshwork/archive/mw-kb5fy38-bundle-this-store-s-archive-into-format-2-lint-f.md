---
id: mw-kb5fy38
title: Bundle this store's archive into format 2 — lint --fix folds the 397 loose archived task files
status: done
category: meta/distribution
verify: "all(exists docs/meshwork/archive/bundle-0001.md, contains docs/meshwork/config.toml /^format = 2$/)"
docs:
  - FORMAT.md#store-layout
seq: 90
created: 2026-12-07T23:30Z
---

The director's instruction on 2026-12-07, after updating the plugin to
v0.6.0: "finish migrating to the new meshwork version".

This repo's deploy needs nothing: it carries no pin, the shim execs the
build from source, and that build says 0.6.0. What is left behind is the
store, `format = 1` with 397 archived tasks as loose files. Bare
`lint --fix` folds them into `archive/bundle-NNNN.md` and sets
`format = 2`.

Asked whether to bundle, the director chose "Bundle to format 2".

Known before the change, from a run on a scratch clone:

- 415 tasks read before and after; `show`, `search` and a task's commit
  list read a bundled task as they read a loose one.
- The published v0.5.0, v0.5.3 and v0.6.0 binaries read the bundled
  store. v0.4.0 refuses it: "store format 2 is newer than this binary
  understands".
- wyndam is the one registered repo pinned at v0.4.0. A `portfolio` read
  from there refuses this store until a session starts in wyndam and the
  plugin's hook moves its pin.
- The same pass respells `../portfolio/<file>` docs links as
  `portfolio#<file>` on two archived tasks, mw-5h2mpn7 and mw-hfvtx0s.
- No script or test in this tree reads the loose archive files of this
  store; `scripts/pins/common.py` splits bundles.

## log
- 2026-12-07T23:30Z created
- 2026-12-07T23:30Z open→doing — claimed by claude (8271eee2-3ee1-42f3-a0e9-fc5b69373eb3)
- 2026-12-07T23:34Z doing→done — verify exit 0 @ b729535+401

## comments
- 2026-12-07T23:34Z [claude (8271eee2-3ee1-42f3-a0e9-fc5b69373eb3)] Done on 2026-12-07 with bare `lint --fix`: 397 archived files folded into `archive/bundle-0001.md` (514,979 bytes) and `archive/bundle-0002.md` (271,794 bytes), `config.toml` now `format = 2`, no file left loose. The director chose it in session, answering "Bundle it to format 2 with `lint --fix`?" with "Bundle to format 2".
  
  Observed after the change, in this checkout: 381 done and 16 dropped, as before; `lint` 0 errors, with `archive-loose` gone; the published v0.6.0 binary counts every task and the published v0.5.3 `lint` exits 0 on it. The pass also respelled `../portfolio/<file>` docs links as `portfolio#<file>` on mw-5h2mpn7 and mw-hfvtx0s, each with its own log line.
  
  Still true: wyndam is pinned at v0.4.0, which refuses a format-2 store. A `portfolio` read from wyndam refuses this store until a session starts there and the plugin's hook moves its pin. Nothing was changed in wyndam.
  
  The deploy needed nothing and nothing in it was changed: no pin, the shim over the build from source, this repo's own prime hook.
