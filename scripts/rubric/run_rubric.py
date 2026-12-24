#!/usr/bin/env python3
"""Run scripts/mine_rubric.py — the §5 falsifier of docs/pending/SPIKE-prioritization-rubric.md — around
its fault, without editing it (Appendix A.4). Read-only over the stores.

    python3 -I scripts/rubric/run_rubric.py [mine_rubric.py's arguments] > <out.md>

Its `base_of` computes `d["seq"] - d["inherit_gain"]`, which raises on an unsequenced task
with a placed live dependent. The intended value is `(seq or 999999) - inherit_gain`; the
expression is replaced in an in-memory copy.

Once mine_rubric.py is repaired, this wrapper refuses to run (the pattern is gone): use the
script itself. MESHWORK_BIN, MESHWORK_REPOS and MESHWORK_COST_JSON pass through.
"""
import os
import sys
import types

SCRIPTS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, SCRIPTS)
# mine_rank runs the binary from each store's directory, so a relative path must be made absolute
# (against the repository) before mine_rubric imports it and it reads the variable.
_bin = os.environ.get("MESHWORK_BIN")
if _bin and not os.path.isabs(_bin):
    os.environ["MESHWORK_BIN"] = os.path.join(os.path.dirname(SCRIPTS), _bin)

src_path = os.path.join(SCRIPTS, "mine_rubric.py")
src = open(src_path, encoding="utf-8").read()
OLD = 'd["seq"] - d["inherit_gain"]'
NEW = '(d["seq"] if d["seq"] is not None else 999999) - d["inherit_gain"]'
if src.count(OLD) != 2:
    sys.exit(f"mine_rubric.py no longer carries the faulty expression twice ({src.count(OLD)}); run it directly")
mod = types.ModuleType("mine_rubric")
mod.__file__ = src_path
sys.modules["mine_rubric"] = mod
exec(compile(src.replace(OLD, NEW), src_path, "exec"), mod.__dict__)
sys.argv = ["mine_rubric.py"] + sys.argv[1:]
sys.exit(mod.main())
