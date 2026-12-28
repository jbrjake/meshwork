# scripts/rubric — the measurements behind the rubric spike's Appendix A

`docs/pending/SPIKE-prioritization-rubric.md` Appendix A asks what a task's cost is and whether the rank
rewards stale or parked work. These scripts produce its numbers. All of them are read-only over
session transcripts and the stores.

**Privacy.** No script names a project. Task-id prefixes come from the `alias` in each sibling
checkout's `docs/meshwork/config.toml`. Span files carry session and task ids, so `spans.py`
refuses an output path inside this repository. `prompts.py` prints the director's prompt text, and
writes nothing.

**Transcripts.** The standard `~/.claude/projects` only. The director, 2026-12-02: *"cost miner
cannot assume full transcript archive access, just the standard ~/.claude, and we cannot assume
that access will be granted by all users."* `CLAUDE_PROJECTS` overrides the root, for fixtures.
The session running a script is skipped (`CLAUDE_CODE_SESSION_ID`): a session that studies
transcripts quotes their transition lines, and they would be counted as its own.

## Time to completion

The span is the director's (2026-12-02). It starts when the agent reads the task, not when it
starts it: *"find when they move to doing, then go back to when they read/show, and if they
didn't read any other tasks in the interim, start with the read, not the doing."* A task the
session filed itself counts from its filing (the director, same day: *"yes"*).

    export OUT=<a directory outside the repo>
    python3 -I scripts/rubric/test_spans.py                   # the rule's checks; exit 0
    python3 -I scripts/rubric/test_spans.py --mutate          # each of 5 broken copies must fail
    python3 -I scripts/rubric/spans.py $OUT/spans.json        # the director's rule
    python3 -I scripts/rubric/report.py $OUT/spans.json       # Appendix A.1's tables
    python3 -I scripts/rubric/interim.py $OUT/spans.json      # what was read between a read and the start
    python3 -I scripts/rubric/why_unread.py $OUT/spans.json   # tasks with nothing to walk back to

Variants of the rule, each a flag on `spans.py`, compared in A.1:

- `--linked`: reads of tasks linked to the one started (an edge of any kind, either way, or a
  shared parent) do not break the run. Edges come from `portfolio q`, a pure read.
- `--clip-at-transitions`: a span that contains another task's `start` or `close` starts at the
  last one.
- `--stop-at-transitions`: the walk back ends at another task's transition.
- `--prime`: a `SessionStart` digest naming the task on a `next →` line counts as a read.

What counts as what, in `spans.py`'s docstring:

- **read:** a `show` header in a tool result, or a `Read`, `cat`, `sed`, `head`, `tail`, `less`
  or `bat` of `docs/meshwork/<id>-*.md`.
- **filed:** an `add` result's minted ids.
- **`doing` and `done`:** the transition lines in tool results. The command text is not used,
  because one Bash call often closes one task and starts the next.

Known limits:

- A read through `q`, `search` or a `show` piped past its header line is not seen.
- A span is measured within one session; work carried across a handoff is not.
- Subagent transcripts are not read.
- An earlier session that quoted another transcript's transition lines still counts them.
- Wall-clock time includes approval holds and idle gaps, and spans overlap when an agent holds
  several tasks at once.

## The falsifier

    MESHWORK_BIN=target/release/meshwork python3 -I scripts/rubric/run_rubric.py > $OUT/rubric.md

`scripts/mine_rubric.py` has not run on its own since `22393cd` (A.4 names the two faults). This
wrapper restores the helpers it lost and patches its one bad expression in memory, without
editing it. It refuses to run once `mine_rubric.py` no longer carries the faulty expression.

## The director's prompts

    python3 -I scripts/rubric/prompts.py '\bbands?\b' --since 2026-09-20

Every human-typed prompt matching a regex, across every session the transcript root holds. This
is how A was checked for any later ruling on bands. Prompts typed mid-turn (`queue-operation`
records) are included. Subagent hand-backs, compaction summaries and harness notices are not.
