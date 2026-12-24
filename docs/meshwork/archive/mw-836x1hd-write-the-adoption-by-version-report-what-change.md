---
id: mw-836x1hd
title: "Write the adoption-by-version report — what changed, in numbers, as repos adopted each meshwork release"
parent: mw-v9em36j
needs: [mw-98k3hfs]
category: meta/docs
verify: "all(exists docs/archive/FIELD-STUDY-adoption-by-version.md, contains docs/archive/README.md FIELD-STUDY-adoption-by-version.md)"
docs: [scripts/busywork-tokens.py, scripts/survey/README.md, docs/archive/cost-baseline.md]
status: done
created: 2026-12-24T22:30Z
---
Continues the README's `numbers` section, which measured two repos before
meshwork and after it (`scripts/busywork-tokens.py`). This report carries the
same measures, and the classifier counts of the 0.5 case study's section 2,
across every release line a repo pinned: sessions before meshwork, then on each
of 0.1 through 0.6. Every number names its denominator and the script that
prints it. The document is a dated measurement, so it lives in `docs/archive/`
with a line in that directory's README.

## log
- 2026-12-24T22:30Z created
- 2026-12-24T22:37Z open→doing — claimed by claude (aa1e0250-e312-457a-9efd-51d1952f541a)
- 2026-12-24T23:24Z doing→done — verify exit 0 @ 82dfd35+18
