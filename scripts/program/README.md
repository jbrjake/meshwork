# scripts/program — the measurements behind the program-read proposal

`docs/archive/PROPOSAL-program-read.md` asks what one read of a program should be: a body of
work that crosses stores, reached from a root task or a set of labels. These scripts produce
its numbers: how large the scope is under each rule for reaching it, what the read would print
and cost, and what the same answer costs as SQL a session writes.

**Privacy.** No script names a project. A store prints as a letter, most tasks in the scope
first, and a task as its store's letter and a number. No title and no id is printed; the seeds
are whatever the command line gives.

**Read-only.** Every read is `portfolio q` through this checkout's shim, which writes nothing
and leaves `sequence.md` alone. The scripts need a registry: run them from a checkout that
`portfolio q` works in.

## Run

    python3 -I scripts/program/reach.py <seed>...     # the scope's size under six rules
    python3 -I scripts/program/read.py <seed>...      # the read's text, masked, and its bytes
    python3 -I scripts/program/recipe.py <repo#id>    # the same answer as four SQL calls

A seed is a root task, `repo#id`, or `label:<label>` for every task of any store carrying it.

## What each one counts

- `reach.py`: six rules, each taking the seeds and everything under them by `parent`. They
  differ in which `needs` they follow (none, those still live, all) and in what comes with the
  task a need reached (nothing, its parents, everything under those parents). Per rule: tasks,
  live tasks, ready tasks with no live child, and tasks per store.
- `read.py`: the scope of rule 2 as four tables: size by store and status; each member that
  has children, with children done of all, its close date and the stores its open needs sit
  in; the ready members a live member waits on, most waiting first, each with its place among
  its own store's ready tasks and whether it is claimed; the live asks by answer state. The
  byte count is of the lines a verb would print, with real ids and titles cut to 56 bytes.
- `recipe.py`: four queries that lead with rule 2 as one recursive clause. Per query: bytes of
  SQL sent, bytes back, rows, seconds. The clause recurses with `UNION`; with `UNION ALL` the
  walk repeats a task once per path to it.
- `common.py`: the union as dictionaries, the reach, and the letters.
