---
id: mw-vzw5bc8
title: "Give the README's repro and postmortem an exists arm — a task that writes its file says so, and the lint example warns only where something is wrong"
category: lint/verify
discovered-from: "mw-4cfm0wm"
docs:
  - .claude/skills/meshwork/references/verifies.md#shapes
  - README.md#work-loop
verify: "all(contains README.md /all.exists repro.log/, contains README.md /all.exists docs.postmortem.md/, lacks README.md /warning.verify-path-missing/, contains scripts/demo.sh /all.exists repro.log/, run cargo test lint_contains_on_own_deliverable, run cargo test demo_script)"
status: done
created: 2026-11-17T20:35Z
seq: 135
parent: mw-pgdgnfm
attachments: [attachments/mw-vzw5bc8/README-lint-example.patch]
blocked-reason:
---

The owner, 2026-12-02, in session (the whole ruling is the comment below): a bare `contains` "is
implying the file should already exist, and so it should warn on lint"; a task that creates its
file carries "a compound verify with an exists and contains". Lint already works that way. Then:
"the readme lint example needs to be updated then."

Why the compound shape exists, which mw-4cfm0wm removed without saying: an `exists <path>` arm
declares that the task is there to write that file, so lint stays quiet until the work lands. A
bare `contains` reads a file that should already be there, so a missing one is worth a warning;
it may have moved.

The change:
- README.md: the repro (`sa-nmvpyqr`) on `all(exists repro.log, contains repro.log /cliff at
  [0-9]+ rows/)`, the postmortem (`sa-jt7zg9w`) on `all(exists docs/postmortem.md, contains
  docs/postmortem.md /^## Root cause/)`. The `lint` fence loses both `verify-path-missing` lines,
  and the sentence under it says why the two tasks carry an `exists` arm instead of explaining
  warnings away. `all(…)` stops at its first failing arm, so the closing-tasks refusal now names
  the `exists` arm.
- `scripts/demo.sh` and `e2e::demo_script_*` follow the repro's verify.
- `lint_contains_on_own_deliverable` pins the half of the ruling no test holds: a done task whose
  deliverable was later removed stays quiet.

Every fence is re-pasted from the README replay (`scripts/check-readme-transcripts.sh`, pinned
seed), never edited by hand.

## log
- 2026-11-17T20:35Z created
- 2026-12-02T20:53Z open→doing — claimed by claude (502a8e67-ffdf-4aa0-98cf-5875cf77a1eb)
- 2026-12-02T21:02Z doing→blocked — README.md's draft is in the tree, uncommitted, for the owner to review and commit (his word, 2026-12-02). Do not commit it and do not discard it. When he has committed it: reopen, close.
- 2026-12-03T03:16Z blocked→open
- 2026-12-03T03:19Z open→done — verify exit 0 @ bb7b758+11

## comments
- 2026-12-02T19:54Z [claude (31f8785e-5f34-4a8b-9f2a-3491c26f6126)] Owner ruling, 2026-12-02, in session: "the way i would _expect_ it to work is to require an 'exists' check in the verify. on tasks with that, lint should not warn when the file doesn't exist. ever. because what matters is it exists when it closes. if the file goes away after, that doesn't mean the task is broken, it could just mean the project refactored later. so when someone is doing a contains and the task creates the file, they need to do a compound verify with an exists and contains, to avoid lint. if it's just a contains, it's implying the file should already exist, and so it should warn on lint."
  
  That is lint at HEAD. `src/lint_verify.rs:34` skips done and dropped tasks, so a deliverable removed after the close never warns; `missing_read_path` (lines 95–134) takes an `exists` arm as declaring its path a deliverable and stays quiet on that path; a bare `contains` on a missing file warns. `tests/suite/lint_verify_paths.rs` pins the open-task half (zz-dlv1–3 quiet, zz-dlv5's bare contains loud); no test pins the done-task half. The skill's teaching (`references/verifies.md:32`) matches the ruling.
  
  Not yet put to the owner: the README's lint fence (`README.md:262–270`) shows two demo tasks that write their files on a bare `contains`, each warned, with a sentence saying the warnings clear once the work writes them. mw-4cfm0wm set that shape on the owner's 2026-11-17 word. Under this ruling those tasks would carry the compound shape, or the sentence would say a bare `contains` means the file should already exist.
- 2026-12-02T20:57Z [claude (502a8e67-ffdf-4aa0-98cf-5875cf77a1eb)] The ruling was read from the raw transcript of the session that recorded it (portfolio project, 31f8785e). It continues past what the comment above quotes: "the readme lint example needs to be updated then. when we simplified it you failed to explain why it was set up the way it was with the compound." So the two tasks that write their files go back to the compound, and the README says what the `exists` arm is for.
  
  Done:
  - `scripts/demo.sh`: the repro on `all(exists repro.log, contains repro.log /cliff at [0-9]+ rows/)`. `e2e::demo_script_closes_on_what_the_work_wrote` expects the refusal that names the `exists` arm. `e2e::demo_script_verifies_refuse_an_empty_file` used to demand one bare `contains`; it now demands the deliverable shape, checks `lint` is quiet on it before the file exists, and still refuses an empty file. Both failed with the demo put back on the bare `contains`.
  - `lint::lint_contains_on_own_deliverable` holds the whole ruling in eight tasks: the compound quiet while open or doing; a bare `contains` loud while open, doing or blocked; done and dropped quiet in either shape; and nothing said once the file exists. It passed on first run, since lint already worked this way, and failed when `lint_verify.rs` was made to lint done tasks.
  - `README.md`, drafted in the tree and NOT committed: seven lines, attached as `README-lint-example.patch`. Both `add` commands, the `cat` of the repro's file (the verify is quoted on disk because it holds a comma), the `why` line, the `lint` fence down to the one `needs-behind` warning, and the refused close. Every changed line was pasted from a replay; the draft replays clean (18 fences, 46 commands), and a diff of the full real output of the old and new README's commands shows those lines and no others.
  
  Two things in the draft are the owner's to read:
  1. The sentence under the lint fence is new prose: "It says nothing about `repro.log` or `docs/postmortem.md`, even though neither exists yet. That's the `exists` in those two verifies: it tells `lint` the task is there to write the file. A bare `contains` means the file should already be there, and `lint` warns when it isn't."
  2. The refused close in the closing-tasks fence now reads `verify failed — exists repro.log: no such path`, because `all(…)` stops at its first failing arm. It read `contains repro.log: missing file — a file that is not there cannot be read` before.
- 2026-12-02T21:02Z [claude (502a8e67-ffdf-4aa0-98cf-5875cf77a1eb)] The owner, 2026-12-02, in session, asked whether to leave the README draft for him or commit it on his word: "yeah i'll review the readme changes when i'm ready, leave them uncommitted". Gate green over 147d516 with the draft in the tree (all nine sections; the README replay ran the draft). Nothing else remains on this task: once he has committed README.md, reopen and close. The verify is green on the draft as it stands.
- 2026-12-03T03:16Z [claude (89875b2a-a162-4afc-a61f-27df22b24db1)] The owner, 2026-12-02, in session, after reviewing the README draft in the tree: "i'm good with the readme changes now. we can close out that task." He rewrote the sentence under the lint fence himself; every fence is as the draft had it (a diff of the attached patch against the tree shows that one line and no other), and the README replays clean, 18 fences and 46 commands.
