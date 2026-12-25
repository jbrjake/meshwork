---
id: mw-xvk2fn0
title: "Read the stores that load when one sibling does not — ready, prime, asks and show lose every other repo's asks to one unreadable store"
status: done
category: core/graph
parent: mw-vzd5c00
discovered-from: mw-j9x7sy5
verify: run cargo test e2e::asks_survive_a_sibling_store_that_does_not_load
docs:
  - docs/DESIGN-meshwork.md#5-canned-verbs--frozen-sql
seq: 90
created: 2026-12-25T17:43Z
---

Found while fixing mw-j9x7sy5, which is the same fault in `why`. Two more single-store reads take the union through the loader that refuses a store it cannot read, and turn its refusal into no union at all:

- `addressed::union()` (src/addressed.rs): `load_stores(&registry).ok()?`. It feeds the asks addressed to this repo in `ready`, `prime` and `asks`, and `answered-by`.
- `show_sibling::find` (src/cli/show_sibling.rs): the same call. It is how `show <repo>#<id>` reads another repo's task.

So with one registered store on a format this binary does not read, every other repo's sessions lose every inbound ask, from every sibling, and say nothing: the digest has no `addressed to this repo` block and the headline counts no ask owed. A sibling on a newer format is the ordinary case of projects that pin different releases. v0.6.0 does the same at both lines.

Read, not yet reproduced: the test this task's verify names is the reproduction.

**Done when** both read the stores that load (`registry::load_readable_stores`, which `why` now uses) and the one that does not is the only one missing: `e2e::asks_survive_a_sibling_store_that_does_not_load` files an ask from alpha to beta, breaks a third store, and shows beta's `ready`, `prime` and `asks` still carry the ask and `show alpha#<id>` still reads it. The verbs that answer for the union keep refusing the store by name.

## log
- 2026-12-25T17:43Z created
- 2026-12-25T17:43Z open→doing — claimed by claude (7eda1ecb-7a51-4c63-93fb-c41f980dc8a5)
- 2026-12-25T17:48Z doing→done — verify exit 0 @ 9bf984c+3

## comments
- 2026-12-25T17:48Z [claude (7eda1ecb-7a51-4c63-93fb-c41f980dc8a5)] Reproduced, then fixed. With alpha's ask to beta in place and a third store, gamma, checked out on `format = 99`: beta's `ready` printed its own two tasks and no ask, and `prime`, `asks` and `show alpha#<id>` lost it the same way. Before gamma broke, all four carried it.
  
  `addressed::union()` and `show_sibling::find` now take `registry::load_readable_stores`. The strict loader has one caller left, the `portfolio` verbs, and the test holds that they still refuse gamma by name.
  
  Each of the two lines is held by the one test: with `union()` on the strict loader it fails at `ready`; with `show_sibling` alone reverted it fails at `show`.
  
  Broken on v0.6.0, fixed at HEAD.
