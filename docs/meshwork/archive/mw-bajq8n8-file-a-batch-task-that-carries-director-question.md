---
id: mw-bajq8n8
title: "File a batch task that carries director-question: as held — today the key lands on an open task and nothing holds the question"
status: done
category: core/lifecycle
discovered-from: mw-c8vnp4d
verify: run cargo test batch_files_a_held_question
docs:
  - .claude/skills/meshwork/references/authoring.md#several-tasks-at-once
seq: 10
created: 2026-12-24T23:10Z
parent: mw-x1fsgma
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
- 2026-12-25T01:32Z handoff by claude (aa1e0250-e312-457a-9efd-51d1952f541a)
- 2026-12-25T01:33Z handoff by claude (aa1e0250-e312-457a-9efd-51d1952f541a)
- 2026-12-25T01:37Z open→doing — claimed by claude (fdbbc65d-07ee-4b54-8c44-125228251f4d)
- 2026-12-25T02:02Z doing→done — verify exit 0 @ d3d2ea2+14

## comments
- 2026-12-25T02:03Z [claude (fdbbc65d-07ee-4b54-8c44-125228251f4d)] Built as `transition::filed_held`: the batch renders the task open and passes the text through `rewritten`, the function `block --director` writes with. `e2e::batch_files_a_held_question` holds four forms of the document to a twin filed open and blocked by the verb, byte for byte.
  
  Choices made here, none of them the director's to make: `status: blocked` is taken beside the key and refused without it; a `blocked-reason:` beside the key is the block's prose; a question or a reason that runs over a line is refused, as `block` refuses a newline. The lint code is `question-unheld`, a warning on open and doing tasks and never on a terminal one.
  
  Checked: `add`, `set` and `import` have no path to the key, so the batch was the one verb that wrote it unheld. A store that batch-filed the key on v0.6.0 shows the warning once it runs this build, and the finding gives the call that holds the question.
