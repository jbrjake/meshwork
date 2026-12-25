---
id: mw-bajq8n8
title: "File a batch task that carries director-question: as held — today the key lands on an open task and nothing holds the question"
status: open
category: core/lifecycle
discovered-from: mw-c8vnp4d
verify: run cargo test batch_files_a_held_question
docs:
  - .claude/skills/meshwork/references/authoring.md#several-tasks-at-once
seq: 300
created: 2026-12-24T23:10Z
---

A batch task that carries `director-question:` is written with the key and
`status: open`. Nothing then holds the question: `ready` offers the task,
`blocked` says nothing is blocked, `lint` is silent, `prime` does not lead with
it, and `reopen <id> --answer` refuses it as holding no question. Reproduced on
2026-12-24 in a scratch store against a build of HEAD and against the v0.6.0
release binary, so every adopter has it:

    ---
    title: Decide the default
    verify: contains out.txt ruled
    director-question: Ship 250ms or keep 1500ms?
    ---

Sessions reach for this form: an adopter running a 0.5.3 binary under the 0.6
skill typed the key into batches twelve times and was refused each time
(`scripts/survey/names.py` over that repo's sessions).

A batch task with the key is filed as `block <id> --director "<question>"`
would leave it: `status: blocked`, the log line, and `prime` leading with it.
A hand-written task file in the same state (the key on a task that is not
blocked) is a lint finding. `docs/pending/CASE-STUDY-sessions-on-0.6.md` §6.4
is where it was found.

## log
- 2026-12-24T23:10Z created
