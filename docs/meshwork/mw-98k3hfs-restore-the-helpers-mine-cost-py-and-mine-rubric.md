---
id: mw-98k3hfs
title: "Restore the helpers mine_cost.py and mine_rubric.py call — now_utc, med and cat2 left mine_rank.py with the stats commit"
status: open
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
