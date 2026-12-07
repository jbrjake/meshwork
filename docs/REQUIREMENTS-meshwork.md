# REQUIREMENTS-meshwork.md

**Status: current.** These are the requirements the tool is built and gated against: `TRACE.md` maps every MUST to its tests, and the gate checks the map. A section added by a later ruling names that ruling in its heading. The GitHub mirror of §H is deferred: the director ruled all of its build (PLAN M3) out indefinitely on 2026-08-14.
**Provenance:** four-agent session-history audit of leras (102 sessions) + sazed (132 sessions), giles machinery review, and Aug-2026 landscape survey, 2026-08-04. Director rulings same day: `br`/beads out (bus-factor-1, SQLite dep), no database of any kind, store = human-readable markdown in git, GitHub = view never store, nerdsnipe knowingly accepted. Name: "taskmesh" was squatted (crypto experiment + PHP SDK + X handle); director ruled adjacent-unused — **meshwork** verified clean in the dev-tool space 2026-08-04.

meshwork is a Rust CLI that stores a project's task graph as markdown-with-frontmatter files in the repo's own git tree, answers SQL over that graph with no database (sahjhan's DataFusion-over-JSONL pattern), shows agents only what they need at the moment they need it, links tasks outward to design docs, links across repos to form one distributed portfolio graph, and pushes an append-only view to GitHub Issues.

## 1. Evidence (why this exists)

| Measured, 2026-08-04 | sazed | leras |
|---|---|---|
| All-time Edit calls targeting TODO.md+HANDOFF.md | 19.75% (927/4,693) | ~16% (641) |
| Sessions reading both files in first 5 tool calls | ~95% (~22K-token tax) | ~90% |
| Worst line-cap thrash episode | 34% of a session's Bash calls; 14 gate failures in 84 min | 26 consecutive tool calls |
| Cap raises (always reactive, never structural) | 500→550 (2026-08-04, `bc590a7`) | 200→300→450→600 in 8 days |

Root cause: a task **graph** stored as prose, gated by a proxy metric (`wc -l`) that gets fought and gamed (leras CLAUDE.md: "131 lines", 38KB).

## 2. Requirements

Keywords MUST / SHOULD / MAY per RFC 2119. IDs are stable; cite as `MW-A1`.

### A. Store

- **MW-A1 (MUST)** Canonical store = one markdown file per task with YAML frontmatter, under `docs/meshwork/` in the owning repo's git tree (flat — task files sit beside the store's config; moved from `meshwork/tasks/` by director ruling 2026-08-06; pre-move stores migrate with a `git mv`, nothing else). Human-readable, hand-editable in any editor; the tool MUST tolerate and re-validate hand edits. (Backlog.md's concept, our schema.) Terminal tasks (done/dropped) live under `docs/meshwork/archive/`, moved automatically by the lifecycle verbs and always loaded — queries and edge resolution are location-blind. The archive MUST NOT grow one file per closed task forever: past 100 loose archived files `lint` warns and `lint --fix` concatenates them into `archive/bundle-NNNN.md` (plain task-document concatenation, ≤ 512 KiB per bundle; the store's format becomes 2), a bundled task stays loaded, queryable and editable through every verb, and `reopen` splits it back out into a file of its own (director request 2026-08-06; FORMAT.md §Bundles).
- **MW-A2 (MUST)** No database. No SQLite, no Dolt, no server, no daemon, no persistent index as source of anything. Queries execute in-memory per invocation (DataFusion `MemTable`, as in `sahjhan/src/query/mod.rs`). A derived JSONL projection MAY exist as a gitignored, regenerable cache; deleting it is always safe.
- **MW-A3 (MUST)** No git hooks installed by default; nothing written outside the repo (and the portfolio repo, §G). Explicit lesson from beads' hook-hijack reports.
- **MW-A4 (MUST)** Task IDs: short repo-prefixed slugs with a random component (e.g. `sz-k7f3x2m`; 7 chars, director-ruled 2026-08-06 — earlier 4-char IDs stay legal, length is never validated), collision-checked against local files at creation. Parallel clones share no state and can mint the same ID (rare — 32^7 ≈ 34.4B combinations, small unmerged windows — but possible), so `lint` MUST detect duplicate IDs post-merge and `lint --fix` MUST re-slug the side with fewer inbound edges, rewriting same-repo references (cross-repo inbound references are reported, never rewritten). A side's inbound edges are the ones git history places on it — the references whose introducing commit held that file and not the other; ties go to the side that entered history first, then the earlier `created:` (FORMAT.md §Merge semantics; director-ruled 2026-10-04). Never renumbered, never reused.
- **MW-A5 (MUST)** Bounded context by construction: one task per file; the description section targets ≤~2KB (≈500 tokens — a byte budget, per MW-D5; a line target here would re-open the gaming hole §1 documents) with long design detail behind `docs:` links (§F). Append-only sections (log, comments) may grow, but read-time output is always capped (§D).
- **MW-A6 (SHOULD)** All frontmatter fields validated against a strict schema by `meshwork lint`; unknown fields warn.

### B. Graph model

- **MW-B1 (MUST)** Typed edges: `needs` (hard dependency; blocks readiness), `parent` (nesting/subtask, arbitrary depth), `discovered-from` (provenance), `relates` (soft).
- **MW-B2 (MUST)** Cycle detection on `needs` + `parent` at lint time; cycles are errors. `dep add`, `set --parent` and `add --batch` refuse the edge that closes one, and every read ends on a cycle that reached the store another way.
- **MW-B3 (MUST)** Cross-repo edges by git repo name: `sazed#sz-k7f3` is addressable from any registered repo (§G). `needs`, `relates`, and `discovered-from` MAY cross repos; `parent` MUST NOT (lint error) — hierarchy is per-repo, and portfolio-level grouping lives in `sequence.md` tranches (MW-G4). Single-repo commands MUST still resolve cross-repo `needs` targets through the registry (direct by-ID lookup, DESIGN §5): a dependency on a `done` task in a sibling repo must not read as blocking merely because the current command is single-repo.
- **MW-B4 (MUST)** Hierarchical categories: one slash-path per task (e.g. `engine/spill/compaction`), arbitrary depth; queries match by whole-segment prefix (`engine/spill` matches `engine/spill/compaction`, never `engine/spillover`).
- **MW-B5 (MUST)** Cross-cutting labels: flat, many per task, orthogonal to categories.
- **MW-B6 (MUST)** `ready` = status `open` ∧ every `needs` target is `done`/`dropped` ∧ no child (via `parent`) is `open`/`doing`/`blocked`. The child clause keeps MW-B8 hierarchies from flooding the queue with saga/epic containers — a container with live children is not actionable; a parent whose children are all closed is (residual work, then close). This is the core queue primitive; its SQL definition is normative (DESIGN §5).
- **MW-B7 (SHOULD)** Parent rollup: a parent is not `done` while open children exist (lint warning, not auto-close).
- **MW-B8 (MUST)** Deep-hierarchy usability with zero method semantics: a user MUST be able to run a saga → epic → sprint → story → task structure purely with category depth and/or `parent` nesting. Config MAY assign display names to category depths (e.g. `levels = ["saga","epic","sprint","story"]`) — cosmetic only. The tool knows nothing about sprints, agile, velocity, or ceremonies, ever (those stay in giles).

### C. Query

- **MW-C1 (MUST)** Real SQL: `meshwork q "SELECT …"` over virtual tables `tasks`, `edges`, `labels`, `comments`, `log`, `repos`, `covers` (DataFusion dialect). No bespoke query language.
- **MW-C2 (MUST)** Canned verbs that expand to defined SQL: `ready`, `blocked`, `tree <id>`, `why <id>` (walks the blocking chain and says what unblocks it).
- **MW-C3 (MUST)** Every command supports `--json` with a stable, versioned shape. Versioned in-band (amended 2026-08-07): the envelope carries `{"meshwork": {"version": …, "schema": …}}` — per-repo pinning makes aggregating output from different binary versions the normal case, so the stream itself must say who produced it.
- **MW-C4 (SHOULD)** Cold `ready` ≤100ms at 1,000 tasks/repo on the owned machines; portfolio union over ~20 repos ≤1s.

### D. Context discipline (the actual point)

- **MW-D1 (MUST)** Flat two-level disclosure: capped one-line-per-task queue views → full single-task view by ID. No command in the agent path dumps the whole store. (Empirical basis: flat beats hierarchical, arXiv:2607.17598.)
- **MW-D2 (MUST)** Every listing capped by default (20 rows; last 3 comments) with an explicit `… and N more` marker; `--all` is opt-in. (giles SessionStart pattern, generalized.)
- **MW-D3 (MUST)** `meshwork prime`: a ≤6KB session-start digest (≈1.5K tokens at the normative approximation of 4 bytes/token — the gate measures bytes) — ready top-N, in-progress, blocked-with-reason — suitable for SessionStart-hook injection. This replaces reading TODO.md+HANDOFF.md at session start (the ~22K-token tax).
- **MW-D4 (MUST)** CLI-first; no MCP server in v1 (CLI ≈1–2K tokens vs 10–50K for MCP schemas).
- **MW-D5 (SHOULD)** Output budgets measured in bytes/approx-tokens, never lines — closes the `wc -l` gaming hole.

### E. Lifecycle & discipline (carried over from CLAUDE-BASELINE)

- **MW-E1 (MUST)** Statuses: `open`, `doing`, `blocked` (must name blocker + unblock condition), `done`, `dropped`.
- **MW-E2 (MUST)** Every task carries a `verify:` command (set at creation via `add --verify` or by hand-edit; missing `verify:` is a lint warning while open and forces `close` to demand `--waive`); `meshwork close <id>` runs it via `sh -c` from the repo root, records exit code + date in the log, and closes only on exit 0. `--waive "<reason>"` is recorded, loud, and queryable. Can't write a verify → the task isn't ready; split out a spike whose deliverable IS the verify (baseline rule, preserved verbatim). Amended by director ruling 2026-08-07: capture without a `verify:` stays legal, but `start` MUST refuse it (writing the done-test is the first unit of the work) and `ready`/`prime` MUST surface the gap loudly (`needs-verify`); `--waive` semantics are unchanged. Amended by director ruling 2026-08-14: the preferred `verify:` form is the DSL (DESIGN §12b) — parsed predicates executed argv-style, never `sh -c`; `run cargo test` MUST observe `ok. N passed` with N ≥ 1 in the output, so a filter matching nothing can never close a task; legacy shell text stays legal forever behind MW-E5 and draws lint's `verify-shell` warning, which presses for migration.
- **MW-E3 (MUST)** Append-only per-task log (dated transitions + one-line notes) in the task body — the durable handoff record, replacing HANDOFF.md narrative.
- **MW-E4 (SHOULD)** `--from <id>` at creation records `discovered-from` provenance; kills the "audit filed in the wrong file, invisible for a day" routing failure.
- **MW-E5 (MUST)** Executing a `verify:` never grants arbitrary shell to unreviewed task content (threat model DESIGN §12b). Task files arrive via git merge and are untrusted input; before running a shell `verify:`, the tool MUST require that its exact text was explicitly approved by the operator of *this clone* (content-hash TOFU, per-clone gitignored state — approvals never merge in). `MESHWORK_TRUST=1` is the whole-checkout grant for CI/gate/test contexts where the checkout itself was reviewed. Git authorship is never a trust signal. Amends MW-E2's `sh -c` sentence; MW-E2 is otherwise intact.

### F. Wiki / doc drill-through

- **MW-F1 (MUST)** `docs:` frontmatter: repo-relative paths with optional `#§-anchors` (baseline's stable-anchor convention) linking a task to its design detail.
- **MW-F2 (MUST)** `meshwork show <id> --docs` resolves links and emits anchor-scoped **excerpts** (capped), not whole files.
- **MW-F3 (SHOULD)** Lint validates that linked anchors exist (warn).

### K. Comments & attachments (director correction)

- **MW-K1 (MUST)** Append-only comments per task. Each comment carries a date and a **self-professed identity** — a free author string (`jon`, `claude/f10a7561`, …). No accounts, no auth, no verification.
- **MW-K2 (MUST)** Attachments: arbitrary files (log excerpts, artifacts, images) stored under `docs/meshwork/attachments/<task-id>/` in the repo tree, referenced from task frontmatter and addressable from comments.
- **MW-K3 (SHOULD)** Lint warns on attachments >1MB (suggest excerpting; keep full logs out of git history when a 50-line excerpt carries the signal).
- **MW-K4 (MUST)** Comments obey §D at read time: default `show` renders the last 3 with a count; `--comments` renders all; the `comments` SQL table exposes everything.

### G. Portfolio (the distributed graph)

- **MW-G1 (MUST)** Per-project scope by default; a repo's tasks travel with the repo — clone, branch, merge like code. Any clone is complete for its repo. No central server, ever.
- **MW-G2 (MUST)** A repo registry in a small dedicated **portfolio git repo**. The committed `repos.toml` maps name → GitHub remote; local paths resolve to `~/Documents/code/<name>` by default, overridable per machine in a gitignored `repos.local.toml` — committed absolute paths would break on the second owned machine. The registry MUST NOT live loose in a directory that is in no repo.
- **MW-G3 (MUST)** `meshwork portfolio <verb>` unions all registered repos into one graph (every table gains a `repo` column); cross-repo `needs` resolve; `portfolio q` gives cross-repo SQL.
- **MW-G4 (MUST)** Master sequencing: a human-readable ordered file in the portfolio repo overlays global priority across repos; `portfolio next` respects it; unsequenced tasks fall back to `repos.toml` order, then per-repo order — the full ordering is total and deterministic. Resequencing = editing that one file.
- **MW-G5 (MUST)** Graceful degradation: an unregistered/absent repo makes its cross-repo edges *unresolved* — reported, and conservatively treated as blocking; never an error, never data corruption.

### H. GitHub push (append-only view, never store)

- **MW-H1 (MUST)** One-way, **append-only** push per repo via `gh`: create issues; post comments (task comments, and status transitions / local edits surfaced *as comments*); expose attachments (as links to the committed files on the remote — they're already in git). Opt-in per repo.
- **MW-H2 (MUST)** Never mutate: no closing, reopening, or deleting issues; no editing issue state, title, body, or labels after creation. A locally-dropped task gets a comment saying so; the GitHub issue stays as a human decision.
- **MW-H3 (MUST)** Idempotent without merge-fragile state: the mirror issue number lives in frontmatter (set once, never changes — merge-safe). Pushed comments carry an invisible content-hash marker; `mirror push` lists the issue's existing markers and posts only unmarked local comments — no pushed-comment counters in frontmatter (a counter merges wrong when two clones interleave comments). Issue creation first searches for the task-ID marker, so two clones racing `mirror push` cannot create two issues. Re-push after no changes is a no-op. Reading the mirror for idempotency is not reading it as authority (MW-H4 intact).
- **MW-H4 (MUST)** GitHub is never read as authority. `mirror status` MAY report drift (e.g. externally closed issues) — as a report for a human, never an auto-import.
- **MW-H5 (MUST)** Every core command works offline with zero network; only `mirror` touches the network.

### I. Concurrency & merge

- **MW-I1 (MUST)** Safe under concurrent Claude sessions in separate clones/worktrees: file-per-task makes creation conflict-free; status edits touch one frontmatter line; logs and comments are append-only at file end. Append-only is not sufficient for vanilla git merge — two sides appending at the same end-of-file is a textbook conflict — so `init` MUST commit `docs/meshwork/.gitattributes` marking `/*.md` and `/archive/*.md` `merge=union` (a git built-in, zero per-clone setup, not a hook: MW-A3 intact). Known cost, accepted: truly conflicting edits to the same frontmatter line union-merge into duplicate YAML keys instead of conflict markers; strict parsing rejects the file and lint repairs it (MW-I2).
- **MW-I2 (MUST)** No locks, no daemon; conflicts resolve via normal git merge; `meshwork lint` detects structural damage post-merge (duplicate frontmatter keys, duplicate IDs, dangling edges) and `--fix` repairs it. A file that fails to parse MUST surface as an error in every command that would have read it — an unparseable task must never silently vanish from queries.

### J. Non-functional

- **MW-J1 (MUST)** Rust, single static binary. Dep posture mirrors sahjhan (clap, serde, serde_json/yaml, datafusion, toml, thiserror; tokio only because DataFusion needs the runtime). No SQLite. No unmaintained hobby deps on the critical path — which rules on the YAML frontmatter parser too: `serde_yaml` is archived (2024) and does not qualify. Decision: `serde_yaml_ng` (maintained continuation, drop-in serde API); fallback `saphyr` if it stalls.
- **MW-J2 (MUST)** meshwork's own code obeys CLAUDE-BASELINE house numbers (500 target / 750 ceiling, 80% coverage, N≥7 bench reps where relevant).
- **MW-J3 (SHOULD)** Buildable/adoptable in one session per repo including TODO.md import (DESIGN §9).
- **MW-J4 (MUST)** Committed end-to-end fixture corpus (DESIGN §13): golden repos + a portfolio exercising every feature and every failure mode this spec names — deep hierarchy, every status, every edge kind, cross-repo and absent-repo edges, cycles, duplicate IDs, unparseable files, blocked-without-reason, oversized attachments, comment merges. E2E tests run the real binary against tempdir copies and compare `--json` output to committed golden files byte-for-byte; goldens regenerate only via an explicit `--bless` + reviewed git diff, never silently.
- **MW-J5 (MUST)** Traceable verification: every MW-* MUST requirement maps to ≥1 named test in an in-repo `TRACE.md`; `verify_meshwork.sh` (DESIGN §14) is the single gate — fmt, clippy `-D warnings`, unit+integration+e2e, coverage ≥80%, file caps 500/750, trace completeness — one exit 0, house pattern (verify_alpha.sh precedent). An untraced requirement fails the gate.
- **MW-J6 (MUST)** The gate runs with zero network: `mirror` tests execute against a stub `gh` on `$PATH` that records invocations and replays canned responses. The live scratch-repo drill in §4 is a manual acceptance step outside the gate.

### S. Analytics — the derived projection (director ruling 2026-09-08; argued in `archive/PROPOSAL-analytics.md`)

- **MW-S1 (MUST)** The binary registers, in every SQL session that serves a query (`q`, `portfolio q`, and any verb built on them), a one-row `clock` table honouring `MESHWORK_TODAY` and the fourteen public views `events`, `spans`, `facts`, `graph`, `asks`, `mentions`, `lineage`, `attention`, `sessions`, `flow`, `hazard`, `pulse`, `upstream` (and `clock`), defined by the SQL published in FORMAT.md §Views. The derivation prose there is normative; the SQL is the reference implementation; the blessed JSON under `fixtures/conformance/expected/views/` is the portable test. Helper views MAY be registered; only the fourteen are contract. Additive: no format or `--json` schema bump.
- **MW-S2 (MUST)** Every view is a pure function of the projection's tables and `clock`. Nothing is persisted; nothing is authored; no view executes text.
- **MW-S3 (MUST)** Stamps parse only in FORMAT.md's two conforming forms; nonconforming stamps project `NULL` and are invisible to every duration. Views scope task rows to loaded stores via `repos`.
- **MW-S4 (MUST)** Recursive derivations carry a depth bound of 64; component labelling stops on convergence. A bound reached is a lint finding (`discovered-cycle`), never a silent cap.
- **MW-S5 (MUST)** `[stats] window_days` (default 7) is the only parameter; it travels as `clock.window_days`, so the published SQL is registered unchanged, and `stats --window` overrides it per call.
- **MW-S6 (MUST)** `prime` renders the repo's `pulse` row at the top of `weather` (before the doing/blocked lines) as ≤ 5 lines, ≤ 800 bytes, zero-valued lines omitted, every count with its denominator, cut loud under the existing budget; and a `cites N closed tasks` tail on the next block when `mentions` reports one.
- **MW-S7 (MUST)** The pulse rendered by `prime` equals `SELECT * FROM pulse` for the same store and `MESHWORK_TODAY`, enforced by a differential test in the gate.
- **MW-S8 (SHOULD)** A `stats [--window] [--json]` verb and `portfolio stats` print the tables of `archive/PROPOSAL-analytics.md` §5.3 as canned `SELECT`s over the views; the surface itself is MW-M1.
- **MW-S9 (SHOULD)** `lint` gains `handoff-cites-closed`, `implicit-edge`, `discovered-cycle`, `seq-collision`, `close-attempts` — warnings.
- **MW-S10 (MUST)** `set --handoff` mints a log line (`- <stamp> handoff by <author>`) so a handoff has an author and an age; the line form is in FORMAT.md's log grammar; `show` carries the derived lines of `archive/PROPOSAL-analytics.md` §5.5.
- **MW-S11 (MUST)** No metric is a velocity, a target, or a forecast. Flow is reported as counts in a named window; no line is extrapolated past `clock.today`.
- **MW-S12 (MUST)** No metric enters the ready order. The ready order is DESIGN §5's; the view layer supplies columns beside it and renders them.
- **MW-S13 (MUST)** No generated prose. Output is numbers, ids, and the store's own words (titles, reasons, handoffs) — never a sentence the tool composed about them.
- **MW-S14 (MUST)** Reads never prune. `q`, `stats`, and `portfolio q`/`portfolio stats` do not touch `sequence.md`; `next` and `ready` keep pruning.
- **MW-S15 (MUST)** Zero network; local checkouts only; `prime`'s scope widens by nothing beyond the union read the inbox already performs.
- **MW-S16 (MUST)** The closure convention is pinned in FORMAT.md §Views and every view obeys it: `done` means *current* status — a reopened task is not a closure — and a date-only stamp is midnight UTC.
- **MW-S17 (MUST)** The `attention` view carries `ready_since`: for a ready task, the moment its ready predicate last became true — the latest of its filing, its own last return to `open`, its last `needs:` target going terminal and its last child going terminal — and NULL for any other task. `ready` prints it as an age on a row from one whole day up, read without registering the views (MW-C4). Lint warns `ready-stale` on a ready task, never an ask, that became ready longer ago than `[decay] triage_days` (default 14) while a task filed after that moment was started or closed. Age alone is no finding, and nothing here moves the order (MW-S12) (argued in `CASE-STUDY-sessions-on-0.5.md` §6.5, item 22).
- **MW-S18 (MUST)** The `upstream` view lists, for each loaded repo, the tasks other loaded repos closed inside the window that no edge joins to any task of that repo, in either direction, with `waited_on` true where that repo's live work waits on the closing repo: a live task's cross-repo `needs`, or a live ask's addressee. A single-repo load holds no rows. `prime` reports the `waited_on` rows closed since its last look as one weather line: a count and where the window starts, omitted at zero, naming no list. The look's end is one stamp in the per-clone `.cache/`, moved by `prime` itself and by no verb or flag, and a missing or unusable one falls back to the window. The line widens `prime`'s scope by nothing (MW-S15) and moves no order (MW-S12) (argued in `CASE-STUDY-sessions-on-0.5.md` §6.5, item 21).

### L. The session ritual — the inbox, the ask lifecycle, the write surface (director ruling 2026-09-20; argued in `archive/FIELD-STUDY-session-transcripts.md` §2.1–§2.3)

- **MW-L1 (MUST)** `add` and `set` accept `--to`, `--answers` and `--relates`; `set` additionally accepts `--body`, `--parent`, `--from`, `--docs <old> <new>` replacing a ref in place, and `--label` and `--unlabel` adding and removing a label. Each writes frontmatter in the invoking repo's own store and transmits nothing. DESIGN §15.12 fences transport, not flags.
- **MW-L2 (MUST)** An ask surfaces in the addressee's `prime` and `ready` until its answering task is `done`. While that task is `open`, `doing` or `blocked` the ask renders `answered-by <gid> (<status>)`. A `dropped` answer re-surfaces the ask: declining to answer leaves it owed.
- **MW-L3 (MUST)** `prime` renders up to ten inbound asks, oldest first, and where more exist names the verb that lists them all. A bare "… and N more addressed" is a defect.
- **MW-L4 (MUST)** An inbound ask past the triage age leads `prime`'s next block, with the local `next →` rendered below it. The order is computed per render; no state records that an ask has led, and no ask is suppressed by having led.
- **MW-L5 (MUST)** A task carrying `to:` does not appear in its own repo's `ready` or `next`. It lists under an `asks out` line carrying the addressee, the age, and the answering task with its status when one exists; `show` on such a task prints the same.
- **MW-L6 (MUST)** `prime`'s footer states, in three lines inside the MW-D3 budget, that a spoken instruction becomes a task before the work starts and the answer is an id; that asks are `to:` lines in the author's own store; that director-scoped fields raise a conflict rather than an edit; that a ruling counts only from the current transcript; and that a session minds its context: at 75% of the window it starts no new task and starts wrapping up to hand off to a new session (director ruling 2026-12-03).
- **MW-L7 (MUST)** Nothing in §L transmits, delivers, or writes into another repo's store. Surfacing stays a read-time join over the union (§15.12).

### M. Verbs on the §6 surface (director ruling 2026-09-20)

- **MW-M1 (MUST)** `stats [--window <n>d] [--json]` and `portfolio stats` print canned `SELECT`s over the §S views — no language, no new data, no ordering effect (MW-S12).
- **MW-M2 (MUST)** `asks` reports inbound and outbound asks, unsuppressed, each with its answered-by state and age. It is the verb MW-L3's line and MW-L5's `asks out` line name.
- **MW-M3 (MUST)** `portfolio search <term>` performs the same literal substring search as `search` across every registered store. It is a read: it never prunes `sequence.md` (MW-S14).
- **MW-M4 (MUST)** `show` states how many comments a task carries alongside the one it renders. No flag is added for the rest (§3).
- **MW-M5 (MUST)** `ready` and `prime` take `--cat <prefix>`, `--label <l>`, `--under <id>` and `--for <repo>`, combined as AND, and list only the ready tasks inside that scope: a category prefix by whole segments (MW-B4), a label, a task with everything beneath it, and the work this store owes a repo — the tasks that answer its asks and the tasks its live tasks `needs:`. A scope drops rows from the ready set and changes neither the set's rule nor its order (MW-S12); `prime`'s weather stays whole-store; a scoped listing says what it was scoped to and how many ready tasks fall outside it; a scope that names no task of the store, or no repo of the registry, is refused (director ruling 2026-11-13 — the four flags, and `--for`'s reach as "Answers + what it waits on").
- **MW-M6 (MUST)** A question only the director can answer is state, never prose. `block <id> --director "<question>"` records it in a field of its own beside the block's reason; `prime` leads with every such task, ahead of the inbox and `next →`, worded as an instruction to put the questions to the director before any other work; the ready set does not carry them. Such a task leaves `blocked` on the director's words: `reopen <id> --answer "<their words>"` records the reply as a quoted comment by the session that heard it and releases the task, and a `reopen` without it is refused. Lint warns on a live task whose block reason, handoff or verify waits on the director with no such record (director rulings: 2026-11-13, a flag over a reserved label; 2026-11-18, the release — "reopen --answer"; 2026-12-03, the word for the person — "let's go with director"). Lint reads its phrases in either word, `director` or `owner`: sessions write both.
- **MW-M7 (MUST)** `lint` takes a scope: `lint <id>` for one task, `lint --session` for the tasks the session author wrote to — filed, closed, imported, or changed by any verb that writes a task's file. The two exclude each other, and `--session` is refused where no session author is set. A scope narrows the rows to the findings on those tasks and the findings that name one, and narrows `--fix` to those tasks' files; it never narrows the counts or the exit status, which are the whole store's. A scoped `--fix` names what it left: other tasks' repairs, and the repairs that belong to the store — the attributes file, the shim, duplicate ids, archive bundling — which only bare `lint --fix` makes (argued in `CASE-STUDY-sessions-on-0.5.md` §6.5, item 24).
- Each verb gains its DESIGN §6 row in the commit that ships it, with `e2e::cli_surface_frozen` re-blessed against a reviewed diff. §6 is never edited ahead of the code.

### N. The verify grammar (director ruling 2026-09-20; a §12b trust-boundary decision)

- **MW-N1 (MUST)** `run cargo test` accepts `package=<crate>` and `target=<name>` tokens, which the executor translates to `--package=<crate>` and `--test=<name>` in the spawned argv, flag and value in one element. The tokens carry no leading dash, their values carry none either, and both pass the existing character class: no author text ever becomes a flag.
- **MW-N2 (MUST)** A `run` argument leading with a dash still refuses, and the refusal names the dash-free spelling where one exists.
- **MW-N3 (MUST)** `lacks <path> <literal|/regex/>` evaluates natively — no process — under the same confinement as `contains`. A path that does not exist **refuses**; absence of the file is never absence of the pattern.
- **MW-N4 (MUST)** `exists` accepts one `*` inside a single path segment, resolved through `src/paths.rs` like every other DSL path. Recursive `contains <dir>/` is rejected (§3).
- **MW-N5 (MUST)** `children done` is a predicate: it holds when no task naming this one as `parent:` is live, evaluates natively — no process, no approval — and refuses a task that no task names as parent, so it cannot hold before the work exists. A `close` or `verify` it refuses lists the live children: id, status, title. No SQL enters the grammar (argued in `CASE-STUDY-sessions-on-0.5.md` §6.5, item 23).

### T. Spec traceability (director ruling 2026-09-20; argued in `archive/PROPOSAL-spec-traceability.md`)

- **MW-T1 (MUST)** A `covers:` frontmatter key carries entries of a clause `ref` plus the `sha` of that clause's text, projected as a `covers` table — never an `edges` row, because the target is a clause, not a task.
- **MW-T2 (MUST)** A clause ref uses its own syntax, distinct from a `docs:` ref, identifying the clause independently of its heading text so that editing a heading does not break a pin.
- **MW-T3 (MUST)** `cover <task> <ref>` writes a pin and `cover --repin` updates it. A hand-written `covers:` pin is a lint error.
- **MW-T4 (MUST)** `spec-drift` fires when a pinned clause's current text hashes differently from its pin.
- **MW-T5 (SHOULD)** `spec list <doc>`, `spec audit <doc>` and a portfolio variant report coverage and drift over a spec document.
- **MW-T6 (MUST)** The hash is computed over clause text as read from disk. Version control is not required for a pin to detect drift; attributing a change to a commit is outside the pin.

## 3. Non-goals (normative — this list is the anti-Jira, anti-nerdsnipe contract)

No web UI. No daemon or background sync. No user accounts, auth, roles, or permissions — identities are self-professed strings (MW-K1). No notifications. No time tracking, estimates, or burndown. No sprint/agile semantics — hierarchy is generic structure only (MW-B8); ceremonies stay in giles. No MCP server in v1. No plugin system. No bespoke query language. No SaaS component. GitHub is never the store and is never mutated beyond append (MW-H2). No two-way sync. Feature requests landing in this list are rejected by default; moving an item out requires a director ruling recorded here.

Scope ruling (2026-08-07): a constrained **verify predicate grammar** (declarative checks that parse instead of shelling out) is NOT the rejected "bespoke query language". That fence bans query DSLs — SQL remains the only query surface — and never covered the execution side; a verify grammar is security posture (MW-E5), in scope. The accompanying trust gate adds no verb and at most one flag (`close --approve`, DESIGN §12b) to the frozen §6 surface.

Ruled out of the reject list (director 2026-08-06): **advisory work claiming.** `start` records a self-professed `claimed-by:` via the MW-K1 chain; close/drop/reopen release it. The accounts/auth fence above holds unchanged — a claim is a string: no locking, no enforcement, concurrency stays git's problem; post-merge double-claims are lint findings, reported and never auto-resolved.

Scope ruling (director ask 2026-08-21): **full-text search** (`search <term>`, DESIGN §6) is NOT the rejected "bespoke query language". That fence bans query *languages* — SQL stays the only one — and a canned-SQL verb over the §4 projection is the `ready`/`blocked` pattern, not a language: the term is a literal substring, no pattern syntax, no operators. The verb exists because the projection alone failed discoverability in the field: sessions fell back to `grep -r` over the store, losing every join against status and edges.

Scope ruling (director lane commit 2026-08-17): **addressed tasks** (`to:`/`answers:` frontmatter, DESIGN §15.12) are NOT the rejected notifications/daemon/sync. Those fences ban things that *run* or *push*; an addressed task is data in its author's store, surfaced by the addressee's own read-time query over the portfolio union — nothing executes, nothing is delivered, nothing crosses a repo boundary in git. The fence text above holds verbatim.

Scope ruling (director 2026-09-20): **a flag that writes local frontmatter** (§L) is NOT the transport DESIGN §15.12 fences — `--to`/`--answers` set a field in the author's own store and deliver nothing; and **three verbs join §6** — `stats`, `asks`, `portfolio search` — each a canned `SELECT` over the §S views in the `ready`/`search` pattern, not a language. Rejected in the same ruling and added to this list: **recursive `contains <dir>/`** in the verify grammar (an unbounded read inside the close gate, and it defeats `verify-self-satisfying`, which keys on the task's own file being named — a directory containing it matches without naming it); **`show --comments <N>`** (MW-M4 states the count instead); and **bands over categories, declared in a per-repo config file**, as the prioritization mechanism — a derived, term-by-term rubric is studied in its place (`pending/SPIKE-prioritization-rubric.md`) and is not ruled. An **authored effort field** stays rejected under the estimates fence above; the spike measured the question, and no ruling has been made on it.

Scope ruling (director 2026-09-08): three clauses on the derived projection (§S). **Log-derived lifecycle statistics** — queue, service and age hours computed from `## log` stamps the tool already writes — are NOT the rejected time tracking or estimates: nothing is authored, nothing is predicted, the numbers are what happened. **Ordering the ready set** by a computed key is NOT sprint semantics: no iteration, no commitment, no ceremony — a deterministic sort over data the store already holds. **Period counts with their denominators** (`flow`: filed, closed, reopened in a named window) are NOT the rejected burndown: no chart, no projection, no target, no line past today. The fence text above holds verbatim; MW-S11–S13 are the enforcement.

## 4. Acceptance gate for v1

`meshwork prime` in a migrated sazed replaces the session-start read of TODO.md+HANDOFF.md at ≤1.5K tokens; two concurrent sessions create tasks, append comments to the *same* task, and close tasks in separate worktrees, then merge without manual conflict resolution; `portfolio ready` unions sazed+leras with a working cross-repo `needs` edge; a `mirror push` creates issues and appends comments on a scratch GitHub repo twice with the second run a no-op; `check-todo.sh` is retired in the pilot repo; a forced duplicate-ID collision merged across worktrees is caught by `lint` and repaired by `lint --fix`; and `verify_meshwork.sh` (DESIGN §14) exits 0 — coverage ≥80%, every MW-* MUST traced to a passing named test (MW-J5). Each requirement's verify command is named in `PLAN-meshwork-build.md` (baseline rule applies to this project too).
