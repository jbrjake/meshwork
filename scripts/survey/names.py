#!/usr/bin/env python3
"""The names agents guessed wrong on the target release: refused batch keys, SQL columns, tables
and functions that do not exist, bad flags — with counts, months and sessions affected.

    python3 -I scripts/survey/names.py
"""
import os
import re
import sys
from collections import Counter, defaultdict

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import drill  # noqa: E402

KEY = re.compile(r"unknown frontmatter key `([^`]+)`")
FIELD = re.compile(r"No field named ([\w.\"]+)")
TABLE = re.compile(r"table '([^']+)' not found")
FUNC = re.compile(r"Invalid function '([^']+)'")
ARG = re.compile(r"error: unexpected argument '([^']+)' found|a value is required for '([^']+)'")
NOTFOUND = re.compile(r"not found in |show is single-repo")
keys, fields, tables, funcs, args = Counter(), Counter(), Counter(), Counter(), Counter()
month = defaultdict(Counter)
sess = defaultdict(set)
argverb = Counter()
for r in drill.rows:
    for cmd, body, _ in drill.calls(r):
        if "meshwork" not in cmd:
            continue
        m_ = r["start"][:7]
        for m in KEY.finditer(body):
            keys[m.group(1)] += 1; month[m_]["batch-key"] += 1; sess["batch-key"].add(r["session"])
        for m in FIELD.finditer(body):
            fields[m.group(1).rstrip(".").split(".")[-1].strip('"')] += 1; month[m_]["q-field"] += 1; sess["q-field"].add(r["session"])
        for m in TABLE.finditer(body):
            tables[m.group(1).split(".")[-1]] += 1; month[m_]["q-table"] += 1
        for m in FUNC.finditer(body):
            funcs[m.group(1)] += 1
        for m in ARG.finditer(body):
            v = drill.ms.MW_CMD.search(cmd)
            args[(v.group(1) if v else "?", m.group(1) or m.group(2))] += 1
        if NOTFOUND.search(body) and body.lstrip().startswith(("meshwork:", "error:")):
            month[m_]["cross-repo-show"] += 1; sess["cross-repo-show"].add(r["session"])
print("refused batch keys:", keys.most_common(40))
print("\nguessed q fields:", fields.most_common(45))
print("\nguessed q tables:", tables.most_common(20))
print("\ninvalid sql functions:", funcs.most_common(12))
print("\nbad flags (verb, flag):", args.most_common(25))
print("\nby month:", {k: dict(v) for k, v in sorted(month.items())})
print("sessions affected:", {k: len(v) for k, v in sess.items()})
