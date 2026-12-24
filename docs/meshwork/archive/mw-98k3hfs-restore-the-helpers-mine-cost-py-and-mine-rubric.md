---
id: mw-98k3hfs
title: "Restore the helpers mine_cost.py and mine_rubric.py call — now_utc, med and cat2 left mine_rank.py with the stats commit"
status: done
category: meta/scripts
discovered-from: mw-8f1na05
verify: contains scripts/mine_rank.py /def cat2/
docs:
  - scripts/mine_rank.py
seq: 320
created: 2026-12-05T18:59Z
---

python3 scripts/mine_cost.py --check dies with AttributeError: module 'mine_rank' has no attribute 'cat2'. Commit 22393cd took cat2, med and now_utc out of scripts/mine_rank.py; scripts/mine_cost.py and scripts/mine_rubric.py still call them. The untracked scripts/rubric/run_rubric.py patches the three names in before it runs mine_rubric.py. Until this is fixed the two cost documents under docs/archive/ cannot be regenerated.

## log
- 2026-12-05T18:59Z created
- 2026-12-24T22:30Z open→doing — claimed by claude (aa1e0250-e312-457a-9efd-51d1952f541a)
- 2026-12-24T22:36Z doing→done — verify exit 0 @ 3fa7b63+7

## comments
- 2026-12-24T22:36Z [claude (aa1e0250-e312-457a-9efd-51d1952f541a)] now_utc, med and cat2 are back in scripts/mine_rank.py with the two imports they need. Observed after the edit: mine_cost.py --check prints 'check: ok' (exit 0); mine_rubric.py runs to 231 lines of tables (exit 0); scripts/rubric/run_rubric.py no longer injects the three helpers and still runs. mine_rank.py --check and mine_rubric.py --check exit 1 on data, not on code: two registered stores have an empty ready set, which is what those checks are for. Gate ran once over the change: all nine sections pass.
