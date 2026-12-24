---
id: mw-wks18a8
title: "Bring the README's paragraph on run up to on=, manifest= and runners"
status: open
category: core/verify
discovered-from: mw-9t3t1d0
verify: "all(contains README.md on=, contains README.md manifest=, lacks README.md per-runner)"
docs:
  - README.md
seq: 30
created: 2026-12-24T00:12Z
blocked-reason:
---

The README's paragraph on `run` (line 322 at 058d734) says the arguments are "validated against a
very restricted per-runner grammar (today `cargo test`, `cargo build`, and `cargo fmt`)". Since
mw-ny9ztnc the parser and DESIGN §12b call `cargo` the tool, and a runner is a place a `run`
executes. The README names neither `on=`, `manifest=` nor runners.

The README is the director's alone. This task holds the question, and whatever is written goes in by
his hand or on his word. What the paragraph would need to say is in
`.claude/skills/meshwork/references/verifies.md` (the two shapes) and `references/runners.md`.

## log
- 2026-12-24T00:12Z created
- 2026-12-24T00:12Z open→blocked — a question for the director: The README still says cargo has a "per-runner grammar" and says nothing of on=, manifest= or runners (shipped unreleased at 058d734). Do you want a draft of that paragraph to edit, or will you write it?
- 2026-12-24T00:16Z blocked→open — director answered

## comments
- 2026-12-24T00:16Z [claude (b4885666-3c64-4d05-a27d-d6addf556a86)] director, asked "The README still says cargo has a "per-runner grammar" and says nothing of on=, manifest= or runners (shipped unreleased at 058d734). Do you want a draft of that paragraph to edit, or will you write it?": "yes, draft but don't commit"
- 2026-12-24T00:16Z [claude (b4885666-3c64-4d05-a27d-d6addf556a86)] The draft is in README.md in the working tree, uncommitted, by the director's word ("yes, draft but don't commit"): per-tool for per-runner, manifest= beside package= and target=, two example lines in the verify block, and one new paragraph on on= and runners after "Nothing an author types ever becomes a flag". The README replay and the arch tests pass with it. It is his to edit and commit; this task closes after he has.
