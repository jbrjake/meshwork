---
id: mw-vzw5bc8
title: "Give the README's repro and postmortem an exists arm — a task that writes its file says so, and the lint example warns only where something is wrong"
category: lint/verify
discovered-from: "mw-4cfm0wm"
docs:
  - .claude/skills/meshwork/references/verifies.md#shapes
  - README.md#work-loop
verify: "all(contains README.md /all.exists repro.log/, contains README.md /all.exists docs.postmortem.md/, lacks README.md /warning.verify-path-missing/, contains scripts/demo.sh /all.exists repro.log/, run cargo test lint_contains_on_own_deliverable, run cargo test demo_script)"
status: open
created: 2026-11-17T20:35Z
seq: 135
parent: mw-pgdgnfm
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

## comments
- 2026-12-02T19:54Z [claude (31f8785e-5f34-4a8b-9f2a-3491c26f6126)] Owner ruling, 2026-12-02, in session: "the way i would _expect_ it to work is to require an 'exists' check in the verify. on tasks with that, lint should not warn when the file doesn't exist. ever. because what matters is it exists when it closes. if the file goes away after, that doesn't mean the task is broken, it could just mean the project refactored later. so when someone is doing a contains and the task creates the file, they need to do a compound verify with an exists and contains, to avoid lint. if it's just a contains, it's implying the file should already exist, and so it should warn on lint."
  
  That is lint at HEAD. `src/lint_verify.rs:34` skips done and dropped tasks, so a deliverable removed after the close never warns; `missing_read_path` (lines 95–134) takes an `exists` arm as declaring its path a deliverable and stays quiet on that path; a bare `contains` on a missing file warns. `tests/suite/lint_verify_paths.rs` pins the open-task half (zz-dlv1–3 quiet, zz-dlv5's bare contains loud); no test pins the done-task half. The skill's teaching (`references/verifies.md:32`) matches the ruling.
  
  Not yet put to the owner: the README's lint fence (`README.md:262–270`) shows two demo tasks that write their files on a bare `contains`, each warned, with a sentence saying the warnings clear once the work writes them. mw-4cfm0wm set that shape on the owner's 2026-11-17 word. Under this ruling those tasks would carry the compound shape, or the sentence would say a bare `contains` means the file should already exist.
