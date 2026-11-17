---
id: mw-4cfm0wm
title: Make every verify in the demo and the README draft a single contains — drop the exists arm and the all() around it
category: meta/demo
discovered-from: mw-jpme29w
relates: [mw-hqrrc5r]
docs: [README.md#work-loop]
verify: "all(lacks scripts/demo.sh /all.exists/, lacks README.md /all.exists repro/, lacks README.md /all.exists docs/, run cargo test demo_script)"
status: open
created: 2026-11-17T20:35Z
---
The owner, in this session on 2026-11-17, on the demo and README draft that mw-jpme29w and mw-hqrrc5r produced: "i do not understand AT ALL why you added AN EXTRA UNNECESSARY AND UNREQUESTED VERIFY AND MADE IT COMPOUND. _GREAT JOB_ making the SIMPLE demo MORE COMPLEX and HARDER TO UNDERSTAND, COMPLETELY DEFEATING my goal!"

**What was done wrong.** The repro, the postmortem and the batch's benchmark were filed on `all(exists <file>, contains <file> …)`. The `exists` arm was there only to keep lint's `verify-path-missing` quiet. It made every verify compound, and because `all(…)` stops at its first failing arm, the refused close still read `exists …: no such path`.

**What changes.**
- `scripts/demo.sh`: the repro is filed on `contains repro.log /cliff at [0-9]+ rows/`. The refusal before the work names `contains`.
- `e2e::demo_script_*` follow: the refusal they expect, and the empty-file check reads the path each `contains` names.
- README.md's draft, still uncommitted and still the owner's: the repro, the postmortem and the benchmark each on one `contains`. Fences that print a verify or a refusal are re-pasted from a replay. `lint` there now reports `verify-path-missing` on those tasks, so the count line in its fence moves to what the run prints; the new warning lines are not pasted in.
- The patch attached to mw-hqrrc5r is rebuilt.

Nothing under `src/` changes. What lint should say about a `contains` on a file the task's own work writes is a separate question, filed beside this one.

## log
- 2026-11-17T20:35Z created
