---
id: mw-ws8vsr5
title: "Name stats' asks directions the way asks does — in is owed by me, out is owed to me; the two labels are swapped"
status: open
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
