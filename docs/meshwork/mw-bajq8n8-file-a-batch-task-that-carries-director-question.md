---
id: mw-bajq8n8
title: "File a batch task that carries director-question: as held — today the key lands on an open task and nothing holds the question"
status: open
category: core/lifecycle
discovered-from: mw-c8vnp4d
verify: run cargo test batch_files_a_held_question
docs:
  - .claude/skills/meshwork/references/authoring.md#several-tasks-at-once
seq: 10
created: 2026-12-24T23:10Z
parent: mw-x1fsgma
handoff: | # 2026-12-25T01:33Z claude (aa1e0250-e312-457a-9efd-51d1952f541a)
  The director ruled on 2026-12-24 that three fixes lead the queue, in
  this
  order: this task (seq 10), then the sign-off reference (seq 20), then
  the two
  root sentences (seq 30). `tree` on this task's parent shows all three;
  the
  parent's body quotes him. Each closes on its own verify and one green
  gate.
  Nothing else in `docs/pending/CASE-STUDY-sessions-on-0.6.md` §8 is
  ruled: file
  and build none of it.
  
  This task. A batch task carrying `director-question:` is written
  `status:
  open` with the key on it, and nothing holds the question. It reproduces
  on the
  v0.6.0 release binary and at HEAD; the task body has the four-line
  batch.
  
  Where to look:
  
  - `src/cli/add_batch_keys.rs` lists the keys a batch accepts
  (`"director-question"` is at line 224) and is where the key gets
  through.
  - `src/cli/transition.rs` is `block --director`: what it writes is the
  target
  state (status blocked, its log line, the key).
  `src/cli/director_question.rs` holds `REASON`, `unanswered` and
  `answer_for`.
  - `src/parse.rs:216` reads the key; `src/lint_prose.rs:214` is the
  director-gate lint, which treats the key's presence as a question held.
  
  What is wanted: a batch task with the key is filed as `block --director`
  would leave it, in the same atomic write as the rest of the batch. A
  task
  file found with the key while not blocked is a `lint` finding, since a
  hand
  edit or a merge can produce the same state.
  
  Red first: the verify names `batch_files_a_held_question`, which does
  not
  exist yet. `tests/suite/e2e_director_question.rs` and
  `tests/suite/e2e_add_batch.rs` are the neighbours. Assert on the reads,
  not
  the file: `ready` omits the task, `blocked` lists it with the question,
  `prime` leads with it, `reopen --answer` releases it.
  
  Not checked: whether `add` (one task, no batch) has a path to the same
  state.
  It has no `--director` flag, so probably not.
  
  The skill line: `references/authoring.md` says a batch key is its schema
  name
  or the flag's spelling. If the key earns a sentence there, it lands in
  the
  same commit.
  
  From the session that mined the transcripts: the pipeline is
  `scripts/survey/` and its working state was in a scratch directory that
  is
  gone; a rerun starts at `union.py`.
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
