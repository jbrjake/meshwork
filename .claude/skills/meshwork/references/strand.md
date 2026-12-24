# A strand: work that crosses repos under one aim

Read this before you answer where work spread over several repos stands:
what is left in which store, which umbrellas are open, which ready task
holds the rest up. One read gives it; a string of `portfolio q` calls is
the slow way to the same four tables.

## The read

```
$ meshwork portfolio strand east#ea-root001 --label launch
strand east#ea-root001 · label launch — 20 tasks in 3 stores, 15 live
by store (open doing blocked · done dropped):
  east   9 0 1 · 4 1
  north  1 1 0 · 0 0
  west   3 0 0 · 0 0
umbrellas (3; children done of all):
  east#ea-lab0001  0/1 · waits on west 2, north 1  The task ea-lab0001
  east#ea-root001  3/10 · waits on north 2, west 2  The task ea-root001
  east#ea-sub0001  1/2 · closed 2026-11-04  The task ea-sub0001
ready blockers (3; waiting · place in its store's queue · claim):
  west#we-dep0001  4 · 3/5 · unclaimed  The task we-dep0001
  north#nr-dep0001  3 · 2/2 · unclaimed  The task nr-dep0001
  west#we-dep0002  3 · 1/5 · claude (session_west)  The task we-dep0002
asks (4 live): answered 1 · being answered 2 · unanswered 1
```

Nothing stores a strand. It is what the seeds reach, computed on each read.

- **Seeds.** A root task, `<repo>#<id>`, and `--label <l>` for every task
  that carries the label. Give any number of each. A bare id works when its
  prefix is a registered store's.
- **Scope.** The seeds, everything under a member by `parent`, and every
  live task a member `needs`, in any store. A closed need is not followed,
  and neither are the parents or siblings of what a need reached. No flag
  widens it. To take more in, add a seed, or put the label or the `needs`
  edge in the store.
- **A seed that names nothing refuses the read**, by name: a strand short
  of a seed would read as the whole one.
- **Umbrellas** are members with children. `3/10` is children done of all.
  `waits on west 2` is two live tasks in `west` that the umbrella or a live
  child of it needs.
- **Ready blockers** are members a session could start now that live
  members wait on, most waited on first. `4 · 3/5 · unclaimed`: four live
  members need it, directly or through others; it is third of five ready
  tasks in its own store's queue; no session holds it. An ask is never one.
  Its answerer holds it, and the last line counts it.

Text cuts a title at 56 bytes and a table at 20 rows. `--json` carries
every member and every row. It is a pure read: `sequence.md` is untouched.

## The statements

Each table is one SQL statement, and the verb's rows are held equal to it.
When the question is not quite a table's, run its statement under
`portfolio q` and change it: write the seeds into the clause below, then
put the clause in front of the statement. A list with no seed holds `''`.

The scope leads every statement. `UNION` drops a task already reached, so
the walk ends by itself; `SELECT g FROM strand` after it lists the members.

```sql
WITH RECURSIVE strand AS (
  SELECT gid AS g FROM tasks WHERE gid IN ('<repo#id>', …)
  UNION
  SELECT gid FROM labels WHERE label IN ('<label>', …)
  UNION
  SELECT CASE WHEN e.kind = 'parent' THEN e.src_gid ELSE e.dst_gid END
  FROM strand JOIN edges e
    ON (e.kind = 'parent' AND e.dst_gid = strand.g) OR (e.kind = 'needs' AND e.src_gid = strand.g)
  JOIN tasks t ON t.gid = CASE WHEN e.kind = 'parent' THEN e.src_gid ELSE e.dst_gid END
  WHERE e.kind = 'parent' OR t.status IN ('open', 'doing', 'blocked'))
```

Size, by store and status:

```sql
SELECT t.repo, t.status, count(*) AS n
FROM strand JOIN tasks t ON t.gid = strand.g
GROUP BY t.repo, t.status
ORDER BY t.repo, t.status
```

Umbrellas:

```sql
, kids AS (
  SELECT e.dst_gid AS umbrella, count(*) AS children,
         count(*) FILTER (WHERE c.status = 'done') AS done
  FROM edges e JOIN tasks c ON c.gid = e.src_gid
  WHERE e.kind = 'parent'
  GROUP BY e.dst_gid),
family AS (
  SELECT umbrella, umbrella AS member FROM kids
  UNION ALL
  SELECT dst_gid, src_gid FROM edges WHERE kind = 'parent'),
waits AS (
  SELECT f.umbrella, n.repo, count(DISTINCT n.gid) AS n
  FROM family f JOIN tasks u ON u.gid = f.umbrella
  JOIN tasks m ON m.gid = f.member
  JOIN edges e ON e.kind = 'needs' AND e.src_gid = f.member
  JOIN tasks n ON n.gid = e.dst_gid
  WHERE m.status IN ('open', 'doing', 'blocked')
    AND n.status IN ('open', 'doing', 'blocked') AND n.repo <> u.repo
  GROUP BY f.umbrella, n.repo),
stores AS (
  SELECT umbrella,
         string_agg(repo || ' ' || CAST(n AS VARCHAR), ', ' ORDER BY n DESC, repo) AS waits_on
  FROM waits GROUP BY umbrella)
SELECT t.gid, t.status, k.done, k.children,
       substr(CAST(f.done_at AS VARCHAR), 1, 10) AS closed, s.waits_on, t.title
FROM strand JOIN tasks t ON t.gid = strand.g
JOIN kids k ON k.umbrella = t.gid
LEFT JOIN facts f ON f.gid = t.gid
LEFT JOIN stores s ON s.umbrella = t.gid
ORDER BY t.status NOT IN ('open', 'doing', 'blocked'), t.gid
```

Ready blockers. `waiting` counts live members only; a task outside the
scope that waits on the blocker is another strand's:

```sql
, waits AS (
  SELECT e.dst_gid AS blocker, e.src_gid AS waiter
  FROM strand b JOIN edges e ON e.kind = 'needs' AND e.dst_gid = b.g
  JOIN strand s ON s.g = e.src_gid JOIN tasks t ON t.gid = e.src_gid
  WHERE t.status IN ('open', 'doing', 'blocked')
  UNION
  SELECT w.blocker, e.src_gid
  FROM waits w JOIN edges e ON e.kind = 'needs' AND e.dst_gid = w.waiter
  JOIN strand s ON s.g = e.src_gid JOIN tasks t ON t.gid = e.src_gid
  WHERE t.status IN ('open', 'doing', 'blocked')),
queue AS (
  SELECT g.gid,
         row_number() OVER (PARTITION BY g.repo ORDER BY g.place, t.created, g.id) AS place,
         count(*) OVER (PARTITION BY g.repo) AS queued
  FROM graph g JOIN tasks t ON t.gid = g.gid
  WHERE g.ready AND t.addressed_to IS NULL)
SELECT q.gid, count(*) AS waiting, q.place, q.queued, t.claimed_by, t.title
FROM waits w JOIN queue q ON q.gid = w.blocker JOIN tasks t ON t.gid = q.gid
GROUP BY q.gid, q.place, q.queued, t.claimed_by, t.title
ORDER BY waiting DESC, q.gid
```

Live asks, by the state of the answer. A dropped answer is no answer:

```sql
SELECT CASE WHEN a.answer_done > 0 THEN 'answered'
            WHEN a.answer_gid IS NOT NULL THEN 'being answered'
            ELSE 'unanswered' END AS state, count(*) AS n
FROM strand JOIN asks a ON a.gid = strand.g
WHERE a.status IN ('open', 'doing', 'blocked')
GROUP BY 1
ORDER BY 1
```
