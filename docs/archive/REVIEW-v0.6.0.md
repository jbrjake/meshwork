# Adversarial review of v0.6.0

Reviewed at `8bde729`, 142 commits past `v0.5.3`, on 2026-12-06. Scope: critical bugs, security holes inside the stated trust boundary (DESIGN §12b: task files arrive by merge and `verify:` is what the tool executes), logic errors, and visible sloppiness. A repo's own committed shim and pin are the project's code and are trusted.

Each finding marked **re-run** was reproduced twice in scratch repos with the HEAD binary: once by a reviewer, once independently. **Reviewer only** means one reproduction, not repeated. "In v0.5.3" means the defect predates this release and ships in it unchanged.

Every finding is fixed; `meshwork tree mw-t3v897v` lists the task for each.

## Critical

1. **A merged task file runs arbitrary commands with no approval.** `src/verify_dsl.rs:354` lets a `package=` or `target=` value start with `-`; `src/verify_exec.rs:185-188` pushes it as its own argv element. `verify: run cargo test package=demo package=--config docs/meshwork/attachments/x/notes.toml two_is_two` hands cargo a config whose `runner` is a shell. A merge touching only two store files ran `id` at `start` (the red-check) and at `close`; `lint` reported 0 errors; the ride-along guard passes because both files are under `docs/meshwork/`. Breaks "no author text ever becomes a flag" and "no leading dashes anywhere". In v0.5.3. **Re-run.**

2. **`lint --fix` deletes a task file.** A duplicate-id file whose name does not contain the id (a task copied by hand to `new-task.md`) is written and then removed: `src/lint_dupes.rs:301-303` computes the new name by replacing the id in the old one, gets the same name, writes it, and removes the "old" path. Output: `fixed 1 file(s)`, `0 error(s)`. An uncommitted copy is unrecoverable. **Re-run.**

3. **`set --body` deletes a task's log and comments.** When the existing body has an unclosed code fence, `src/edit.rs:395-397` finds no unfenced tail heading and rewrites the file as frontmatter plus the new body. `add --body` accepts the unclosed fence silently, lint says "close the fence", and the natural repair is the `set --body` that destroys the history. **Re-run.**

4. **`close` erases what other sessions wrote during the verify.** `src/cli/close.rs:207` reads the file, the verify runs for up to 300s, and `:247` (pass) and `:263-265` (fail) write text derived from the stale read. A comment and a handoff made mid-verify both exited 0 and are absent afterwards. Reproduced by two reviewers; the read-then-write shape confirmed in the source.

5. **`q` writes files, and the skill grants it without a prompt.** `src/tables.rs:126` builds a default `SessionContext` and `src/cli/query.rs:175` runs user SQL through it; nothing in `src/` uses `SQLOptions`. `COPY … TO`, `CREATE TABLE`, `INSERT` and `DROP TABLE` all exit 0. `q "COPY (SELECT 'overwritten' AS x) TO 'notes.txt' …"` replaced a committed file; a reviewer wrote `.claude/settings.local.json` the same way. `SKILL.md:43-44, 55-56` pre-grants `q *` and `portfolio *`, and `references/asks.md:60` calls `portfolio q` a pure read. Only paths with an extension can be written; there is no read primitive. In v0.5.3. **Re-run.**

## Logic

6. **A needs cycle hangs `lint` and `stats`.** `dep add` accepts cycles ("cycles stay lint's job", `src/cli/dep.rs:4`); the `g_up` walk in `FORMAT-views.sql:112-116` is a `UNION ALL` to depth 64 with no dedup. Four `dep add` calls (a↔b, a↔c) all exit 0, and `lint` was still running at 20s; a reviewer saw 3.2 GB RSS at two minutes. The verb that reports the cycle is the one it hangs. **Re-run.**

7. **A bare store alias is accepted as an id and hits an arbitrary task.** `src/store.rs:341-357` matches `starts_with("{id}-")`. `drop re --reason typo` printed `re open→dropped` and archived the first task; `comment` and `set` do the same. **Re-run.**

8. **`set <id> --parent <id>` is accepted, and `tree <id>` then aborts with a stack overflow.** `src/cli/set.rs` checks existence only; `src/cli/graph.rs:86-135` recurses with no visited set. **Re-run.**

9. **`set` does not replace a block value.** `src/edit.rs:79-100` replaces the key line only, against FORMAT.md ("MUST take every line of it"). After `set --verify 'exists f.txt'` on a task whose verify was a `|` block written by `add --batch`, the verify reads `exists f.txt test -f f.txt && test -f docs/meshwork/config.toml` while the verb prints `verify set`. Same for `set --title` and `block --reason`. **Re-run.**

10. **Without a session author the claims rule misfires both ways.** `start` resolves `--as` → env → `default_author` (`src/cli/transition.rs:85`); `prime` reads the env only. With no `MESHWORK_AUTHOR` — any harness the shim does not recognise, or a person at a terminal — a second session's `start` is told `is already doing — claimed by <git user>; nothing changed`, exit 0, and the claimant's own `prime` lists its task under "claimed <24h ago, may be running — leave". **Re-run.**

11. **`close` silently discards an open director question.** Plain `reopen` is refused, but `close` on the same task prints `blocked→done (verify exit 0)`, `prime` shows no question, and the archived file keeps `blocked-reason: a question for the director`. A reviewer reports `drop` then `reopen` does the same. **Re-run** (the `close` path).

12. **The hook moves the pin when the binary never lands.** `hooks/session-start.sh:87-88`: the `mkdir … && mv` is unchecked and `changed` is set on the next line regardless. With an unwritable or full `~/.meshwork` the hook prints "this project is now at <tag> — fetched the binary", rewrites the pin, and every verb is broken. `plugin_upgrade_failed_fetch_changes_nothing` covers a failed `curl` only. **Re-run.**

13. **A bad cached binary is permanent.** The hook's only test is `[ -x ]` (`:67`), so a truncated file in the cache is accepted and never re-fetched. `references/install.md:50-51` pipes `curl | tar -xz -C "$DEST"` into the live cache path, which leaves exactly that after an interrupted download. **Re-run.**

14. **`close --waive` takes its reason unchecked.** `src/cli/close.rs:209-223` refuses only `<…>` placeholders. A newline archives an unparseable file (`reopen` refuses it, `lint --fix` cannot mend it) and forges a date-first log line; an empty reason is accepted. Two reviewers.

15. **A clean union merge corrupts a field with no error.** Side A `set --docs README.md`, side B `set --cat engine/doors --docs docs/other.md`: merge rc 0, valid YAML, category reads `engine/doors - README.md`, the README link is gone, lint is silent. FORMAT.md's merge semantics names duplicate keys as the failure mode; this yields none. Reviewer only.

16. **`lint --fix` on a duplicated block key drops the key line only**, so its items attach to the key above (`src/cli/lint_fix.rs:306-334`), logged as "kept the first value". Reviewer only.

17. **`prime`'s budget can cut the director-questions block.** The weather prints one uncapped row per `doing` and `blocked` task (`src/cli/prime_render.rs:160-184`) above the questions. A reviewer lost the block at 46 blocked tasks, exit 0. The largest real store has 9. Reviewer only.

18. **Lesser, reviewer only.** Archive moves overwrite an existing file of the same name (`src/store.rs:214`). `children done` skips an unparseable child, so an umbrella passes over it (`src/verify_exec.rs:82-84`). A cross-repo `needs` under a repo's former name is ready locally and blocked in `portfolio ready`. Concurrent verbs on one file or bundle lose writes that exit 0 (read-modify-write, no temp-and-rename). `set --body` on a bundled task with an unfenced `---`/`id:` example mints a phantom task. `lint --fix` rewrites a body bullet instead of a `../repo` docs link and is not idempotent there.

## Sloppy

19. **`mirror push` sends the user on an errand for an unbuilt feature**: it refuses with a `git remote set-head` / `[mirror] allow_non_default` fix before saying "mirror is not built yet" (`src/cli/stubs.rs:27-34`).
20. **Stale `--help`.** `set`'s summary names 3 of its 12 flags. `add --verify` omits `lacks` and `children done`. `lint --fix` describes two of its repairs. `--docs` spells its link `path#§-anchor`.
21. **`lint --explain <typo>` exits 0** with "no nosuchcode findings".
22. **`add` reports success over files it minted invalid**: `--docs "a: b"`, `--label "a]b"`. Reviewer only.
23. **`q` help is wrong in places**: reached-for names it advertises fail beside `*`; a hint says `repo` is a column of views that lack it. Reviewer only.
24. **README and skill disagree on `cargo install`** (`README.md:652` offers it; `references/install.md:6` says never).

## Checked and sound

The 0.6.0 notes' claims reproduce. Version stamps, asset names and URLs agree across the hook, `install.md` and `release.yml`; every `uses:` is SHA-pinned. Frontmatter forgery through `--answer`, `--director`, `--reason`, titles and comments is refused or neutralised. Path confinement holds for verify paths, docs links and ids. The 24h claim boundary is right. `FORMAT-views.sql` is byte-identical to what `mine_views.py --sql` prints. `lint --fix` on a copy of this store folded 351 archived files with tasks, comments, log and edges unchanged, and a second run changed nothing.
