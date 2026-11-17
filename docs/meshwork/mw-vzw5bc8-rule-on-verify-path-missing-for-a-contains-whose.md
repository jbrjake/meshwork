---
id: mw-vzw5bc8
title: "Rule on verify-path-missing for a contains whose file the task's own work writes — today the quiet form is a compound all(exists, contains), which the owner called unnecessary"
category: lint/verify
discovered-from: "mw-4cfm0wm"
docs: [.claude/skills/meshwork/references/verifies.md#shapes]
verify: run cargo test lint_contains_on_own_deliverable
status: open
created: 2026-11-17T20:35Z
---
Found 2026-11-17 while reworking the quick-start demo.

`verify-path-missing` (`src/lint_verify.rs`, `missing_read_path`) warns on any `contains <path>` whose file is not in the tree: "the task can never close until it appears; if the file moved, re-point the verify". It cannot tell a file that moved from a file the task exists to write. The only way to quiet it is an `exists <path>` arm in the same verify, and `references/verifies.md` teaches that as the deliverable-file shape: `all(exists <path>, contains <path> <marker>)`.

That shape went into the demo and the README draft to keep the README's `lint` transcript at one warning. The owner, in this session, on seeing it: "AN EXTRA UNNECESSARY AND UNREQUESTED VERIFY", "making the SIMPLE demo MORE COMPLEX and HARDER TO UNDERSTAND".

So the plain form an author reaches for first, `contains repro.log /cliff at …/`, is the one lint nags, on every store, until the work is done. Measured on the README's replay with the three demo tasks on a bare `contains`: its `lint` fence goes from one warning to four.

**The question is the owner's.** Whether lint stays as it is, stops warning on a `contains` whose task is still open and whose file has never existed in git, or says something gentler; and whether the skill keeps teaching the compound shape. Nothing here is decided and nothing is built until he rules. The verify names a test that does not exist yet.

## log
- 2026-11-17T20:35Z created
