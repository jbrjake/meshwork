---
id: mw-4cfm0wm
title: Make every verify in the demo and the README draft a single contains — drop the exists arm and the all() around it
category: meta/demo
discovered-from: mw-jpme29w
relates: [mw-hqrrc5r]
docs: [README.md#work-loop]
verify: "all(lacks scripts/demo.sh /all.exists/, lacks README.md /all.exists repro/, lacks README.md /all.exists docs/, run cargo test demo_script)"
status: done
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
- 2026-11-17T20:35Z open→doing — claimed by claude (178690ab-c42a-4502-b648-291b76a32a04)
- 2026-11-17T20:44Z doing→done — verify exit 0 @ d40c3f6+4

## comments
- 2026-11-17T20:44Z [claude (178690ab-c42a-4502-b648-291b76a32a04)] Closed on a green gate at d40c3f6 plus the README draft: verify_meshwork ALL SECTIONS PASS, 418 tests, README replay 18 fences / 46 commands. The run before it failed section 9, and that is what the seed is for: with the repro and the postmortem each on a bare contains, the README's lint fence has two verify-path-missing lines, lint orders them by id, and random ids put them either way round. Two standalone replays had passed by luck. Probed under eight seeds, twice each: the result follows the seed alone, and four of the eight fail at the fence. The harness pins ID_SEED = 1; HEAD's README and the owner's snapshot replay clean under it too. Both demo tests were watched failing against the compound verify before the demo changed.
