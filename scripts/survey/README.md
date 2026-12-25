# scripts/survey — a friction survey over session transcripts

The pipeline behind `docs/archive/CASE-STUDY-sessions-on-0.5.md`, `docs/pending/CASE-STUDY-sessions-on-0.6.md`
and `docs/archive/FIELD-STUDY-adoption-by-version.md`: select sessions where the director had to
say more than the opening prompt, count what can be counted, and hand the rest to analyst agents
through a reader that anonymizes on the way out. Read-only over transcripts and repositories.

**Privacy.** No script names a project. Repo labels, task-id aliases and pin histories are derived
when the index is built, from the sibling directories of this checkout. The index and everything
derived from it hold private prompt text, so state lives in `$SURVEY_WORK`, and the scripts refuse
a path inside the repository. Nicknames a directory listing cannot know go in
`$SURVEY_WORK/scrub-extra.txt`, one `phrase = <repo directory name>` or `phrase = director` per line.

## Run

    export SURVEY_WORK=<a directory outside the repo>
    export CLAUDE_PROJECTS=<transcript archive>/projects      # default ~/.claude/projects
    python3 -I scripts/survey/union.py <dir> <root> [<root> …] # or: one tree out of an archive and the live transcripts
                                                              # <dir> first: it replaces links it made, and stops
                                                              # untouched at a path that is there and is no link

    python3 -I scripts/survey/index.py --era v0.5             # every session once -> index.json
    python3 -I scripts/survey/batch.py counts                 # the selection funnel
    python3 -I scripts/survey/batch.py census                 # every selected director prompt, scrubbed
    python3 -I scripts/survey/telemetry.py build              # per-session counts -> telemetry.json
    python3 -I scripts/survey/telemetry.py report             # before/on tables, the wrap-up prompt
    python3 -I scripts/survey/cohort.py                       # focus clauses, after the wrap-up, where lessons go
    python3 -I scripts/survey/names.py                        # refused batch keys, guessed SQL names
    python3 -I scripts/survey/verbs.py                        # share of sessions using each verb and flag
    python3 -I scripts/survey/drill.py errs|shell|flags|timing
    python3 -I scripts/survey/sql.py summary|top
    python3 -I scripts/survey/read.py <session-id>            # one session, windowed and scrubbed
    python3 -I scripts/survey/features.py build               # what sessions did with the release's additions
    python3 -I scripts/survey/features.py report|questions    # uptake, each printed hint, the held questions
    python3 -I scripts/survey/versions.py build               # busywork, tokens, the session-start read, per session
    python3 -I scripts/survey/versions.py report|models|pairs|weight|stores   # every release line, side by side
    python3 -I scripts/survey/batch.py batches 8 3            # -> $SURVEY_WORK/batches/*.txt
    python3 -I scripts/survey/batch.py batches 8 1 every      # …every session in which the director typed again
    python3 -I scripts/survey/features.py batches 2           # -> batches/hints-NN.txt, the sessions richest in hints

`--era` is the release line: a session is *on* it when the pin in force in its repo's
`.meshwork-version` history at the session's start is of that line, *before* or *after* otherwise; this checkout builds from source, so its own sessions are *tool*
from the line's first tag and *tool-before* ahead of it. A session still being written when the
index is built is left out. `versions.py` does not use the era: it gives every session of an
adopting repo the line that repo had pinned when the session started.

## Analysts

`BRIEF.md` is what each analyst reads: a primer, what the tool already has, the reader, the privacy
rules, and four tracks — A friction, B SQL, C the sessions that needed no second prompt, D the
lines the tracker prints at a transition and what a session did next. One agent
per batch file, about a dozen sessions each; a smaller model is enough. The prompt per agent:

> Read `<SURVEY>/BRIEF.md` in full, then do Track A for `<WORK>/batches/friction-03.txt` (first
> column is the session id). Write `<WORK>/out/friction-03.jsonl` and `<WORK>/out/friction-03.notes.md`.
> Read transcripts only through the reader; no project names, ids or paths in anything you write.
> Final message: at most 120 words.

Then:

    python3 -I scripts/survey/aggregate.py counts|families|cat <CODE>|sql|happy|notes
    python3 -I scripts/survey/aggregate.py leak [file …]      # names and foreign ids in outputs or a draft

## Before writing anything down

- Reproduce every tool behaviour a finding rests on against the current binary in a scratch store.
- Re-render a sample of analyst records with `read.py <id> --turn N` and compare.
- Run `aggregate.py leak` over the draft.
