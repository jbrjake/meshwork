#!/usr/bin/env python3
"""What the same read costs as SQL a session writes: four `portfolio q` calls from one root.

    python3 -I scripts/program/recipe.py <repo#id>

Read-only over the portfolio union. Every query leads with the same recursive clause, the
scope of `reach.py`'s rule 2 written as SQL. It recurses with UNION, which drops a task it has
already reached; UNION ALL walks every path to a task again and does not finish on a graph
this size. Prints, per query, the bytes of SQL sent, the bytes that came back, the rows and
the seconds. No row is printed.
"""
import os
import subprocess
import sys
import time

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import common as c  # noqa: E402

REACH = """WITH RECURSIVE reach AS (
  SELECT gid AS g FROM tasks WHERE gid = '{root}'
  UNION
  SELECT CASE WHEN e.kind = 'parent' THEN e.src_gid ELSE e.dst_gid END AS g
  FROM reach JOIN edges e ON (e.kind = 'parent' AND e.dst_gid = reach.g) OR (e.kind = 'needs' AND e.src_gid = reach.g)
  JOIN tasks t ON t.gid = CASE WHEN e.kind = 'parent' THEN e.src_gid ELSE e.dst_gid END
  WHERE e.kind = 'parent' OR t.status IN ('open','doing','blocked'))"""
QUERIES = [
    ("size", """
SELECT t.repo, t.status, count(*) AS n FROM reach JOIN tasks t ON t.gid = reach.g GROUP BY 1, 2 ORDER BY 1, 2"""),
    ("umbrellas", """,
kids AS (SELECT e.dst_gid AS g, count(*) AS n, count(*) FILTER (WHERE c.status = 'done') AS d
  FROM edges e JOIN tasks c ON c.gid = e.src_gid WHERE e.kind = 'parent' GROUP BY 1)
SELECT t.gid, t.status, k.d, k.n, substr(CAST(f.done_at AS VARCHAR), 1, 10) AS closed, substr(t.title, 1, 56) AS title
FROM reach JOIN tasks t ON t.gid = reach.g JOIN kids k ON k.g = t.gid LEFT JOIN facts f ON f.gid = t.gid
ORDER BY t.status = 'done', t.gid"""),
    ("ready blockers", """
SELECT g.gid, g.unlock, t.claimed_by, substr(t.title, 1, 56) AS title
FROM reach JOIN graph g ON g.gid = reach.g JOIN tasks t ON t.gid = g.gid
WHERE g.ready AND g.live_children = 0 AND g.unlock > 0 ORDER BY g.unlock DESC, g.gid LIMIT 10"""),
    ("asks", """
SELECT CASE WHEN a.answer_status = 'done' THEN 'answered' WHEN a.answer_gid IS NOT NULL THEN 'being answered'
  ELSE 'unanswered' END AS state, count(*) AS n
FROM reach JOIN asks a ON a.gid = reach.g WHERE a.status IN ('open','doing','blocked') GROUP BY 1 ORDER BY 1"""),
]


def main():
    if len(sys.argv) != 2:
        sys.exit("usage: give the program's root task as repo#id")
    reach = REACH.format(root=sys.argv[1].replace("'", "''"))
    print(f"the clause every query leads with: {len(reach.encode())} bytes")
    sent = came = 0
    for name, rest in QUERIES:
        sql = reach + rest
        start = time.time()
        run = subprocess.run([c.SHIM, "portfolio", "q", sql], capture_output=True, text=True)
        if run.returncode != 0:
            sys.exit(f"{name}: {run.stderr.strip()}")
        rows = run.stdout.count("\n") - 2
        sent += len(sql.encode())
        came += len(run.stdout.encode())
        print(f"{name:15s} sql {len(sql.encode()):5d} B  out {len(run.stdout.encode()):5d} B  "
              f"rows {rows:3d}  {time.time() - start:5.1f} s")
    print(f"{'all four':15s} sql {sent:5d} B  out {came:5d} B")
    # The same clause with UNION ALL, which needs a depth cap to end at all.
    for cap in (6, 10):
        walk = (reach.replace("  UNION\n", "  UNION ALL\n")
                .replace("SELECT gid AS g FROM", "SELECT gid AS g, 0 AS d FROM")
                .replace("END AS g\n", "END AS g, reach.d + 1 AS d\n")
                .replace("WHERE e.kind = 'parent' OR t.status IN ('open','doing','blocked'))",
                         f"WHERE reach.d < {cap} AND (e.kind = 'parent' OR t.status IN ('open','doing','blocked')))"))
        row = c.q(walk + " SELECT count(*) AS walked, count(DISTINCT g) AS tasks FROM reach")[0]
        print(f"with UNION ALL, capped at depth {cap:2d}: {row['walked']} rows walked for {row['tasks']} tasks")


main()
