---
id: mw-ws8vsr5
title: "Name stats' asks directions the way asks does — in is owed by me, out is owed to me; the two labels are swapped"
status: done
category: cli/stats
verify: run cargo test stats_asks_line_names_in_as_owed_by_me
created: 2026-10-27T13:18Z
seq: 110
parent: mw-pgdgnfm
---

`stats`' asks line names the two directions backwards. `pulse::asks` (`src/pulse.rs:226-233`) counts
`in_n` over tasks whose `to:` names this repo — asks another repo makes of this one, which this repo
owes — and `out_n` over this store's own `to:` tasks, which other repos owe it. `cli/pulse.rs:118-119`
prints `in` as "owed to me" and `out` as "owed by me".

Seen at meshwork `7d13fef` in the 2026-10-27 portfolio status refresh. In wyndam, `meshwork stats`
prints `- asks: owed by me 1 (oldest 68.8d)`; `meshwork asks` there lists its one ask out,
`wy-epwnd25` → leras at 69 d, and its one ask in, `leras#le-ys5mv15` at 56 d — the 68.8 d is the
outbound ask's. In portfolio, `stats` prints `owed by me 3 (oldest 48.8d)` where `asks` lists 7 in
and 3 out.

Done is the two labels matching `asks`' "in" and "out", with a test that fails on the swapped pair.

## log
- 2026-10-27T13:18Z created
- 2026-12-02T20:32Z open→doing — claimed by claude (502a8e67-ffdf-4aa0-98cf-5875cf77a1eb)
- 2026-12-02T20:52Z doing→done — verify exit 0 @ a9a7b29+12

## comments
- 2026-12-02T20:34Z [claude (502a8e67-ffdf-4aa0-98cf-5875cf77a1eb)] The two labels in `cli/pulse.rs` `asks()` are swapped back: in is "owed by me", out is "owed to me", in the order `asks` lists them. `e2e::stats_asks_line_names_in_as_owed_by_me` takes `asks` as the reference on the linked fixture (left: in 0, out 3; right: in 3, out 0) and holds `stats` and `prime` to it; a unit test beside the renderer holds both halves on one line. Both were red on the swapped pair. Three assertions in `e2e::prime_pulse_asks_match_union` and `e2e::asks_out_line_answered_state` had pinned the swapped labels and are turned round. This repo's prime now reads "owed by me 3 · owed to me 1" beside `asks in (3)` and `asks out (1)`. The README replay passes unchanged; no transcript shows the line. `docs/PROPOSAL-analytics.md` keeps its mock-up line, which is the proposal's and not a claim about the binary.
