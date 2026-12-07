# scripts/pins — the measurements behind the citation-pins proposal

`docs/pending/PROPOSAL-citation-pins.md` asks whether a `docs:` link that names a spec clause should pin
itself. These scripts produce its numbers: how `docs:` links and `covers:` pins sit beside each
other in the stores, what pins have cost to keep, which sessions ran the pin verbs, and what a
built binary does with the shapes the proposal weighs.

**Privacy.** No script names a project. A store is a sibling directory of this checkout that
carries `docs/meshwork/`; each prints as a letter, most pins first, and this checkout under its
own name. Counts only: no task id, title, path, prompt or command text is printed.

**Read-only.** `links.py`, `repins.py` and `verbs.py` read task files, the documents they link,
`git log` and transcripts. `probe.py` runs a built binary in a scratch directory it is given,
and refuses one inside this repository: its fourth probe copies another store's task files there.

## Run

    python3 -I scripts/pins/links.py                          # where docs: links land, which are pinned
    python3 -I scripts/pins/repins.py                         # minted against repinned, from the stores' logs
    CLAUDE_PROJECTS=<transcript root> \
      python3 -I scripts/pins/verbs.py                        # sessions per verb, the shape of cover calls
    python3 -I scripts/pins/probe.py <binary> <scratch dir>   # four probes of a built binary

## What each one counts

- **`links.py`** — every `docs:` link of every task, loose files and archive bundles alike. A
  link's fragment is matched to a heading by the two slug rules of `src/docs.rs` (prefix at a `-`
  boundary), headings inside fenced code not counting, and the link is classed by that heading:
  it carries a clause anchor, sits inside a clause, holds clauses, or touches none. A link on a
  clause is *pinned* when the same task's `covers:` names that clause. It also counts the
  sections with no anchor that several live tasks link.
- **`repins.py`** — `cover` writes `- <stamp> cover <ref> @<sha12>` into the task's log for every
  pin it writes. The first line for a (task, ref) is the mint; each later one is a repin, and a
  repin whose hash equals the line before it changed nothing. Beside them: the commits that
  touched the store's pinned documents.
- **`verbs.py`** — the `command` of each Bash tool call, and nothing else of a transcript, so a
  verb named in skill text or a digest never counts. A session is counted under the store whose
  checkout it started in. `CLAUDE_PROJECTS` names the transcript root (default
  `~/.claude/projects`); the session running the script is skipped.
- **`probe.py`** — in a scratch store: whether a `docs:` link resolves when its fragment is a
  clause id; what the binary says of a frontmatter key it does not know; what it says of a
  `docs:` item written as a map; and what resolving a pin costs, as the difference between `q`
  timed with a pinned store's documents present and removed.

## What they do not show

The heading match is this directory's copy of the binary's slug rules, not the binary: a link the
binary resolves by a rule added since is missed. `verbs.py` sees a verb only when it is typed
after the word `meshwork` in a Bash call; a script that runs it is one call, however many pins it
writes. Nothing here reads which rows of a `spec audit` report a session acted on.
