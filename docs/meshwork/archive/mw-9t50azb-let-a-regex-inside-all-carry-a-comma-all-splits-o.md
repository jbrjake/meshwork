---
id: mw-9t50azb
title: "Let a regex inside all(…) carry a comma — all() splits on every comma, so /x{2,3}/ or a CSV pattern is refused as a regex missing its delimiter"
status: done
category: core/verify
discovered-from: mw-hqrrc5r
verify: run cargo test verify_dsl::all_keeps_a_comma_inside_a_regex
docs:
  - docs/DESIGN-meshwork.md#12b-trust-boundary
created: 2026-11-17T20:22Z
seq: 130
parent: mw-pgdgnfm
---

Observed 2026-11-17 while drafting the README's batch transcript for mw-hqrrc5r, on the binary at 27d597e:

```
verify: all(exists bench/spill.csv, contains bench/spill.csv /^1048576,[0-9]+/)
```

`add --batch` refused it: "verify `…` is keyword-led but does not parse (regex needs both / delimiters: /^1048576)". `all(…)` splits its inside on every comma (`src/verify_dsl.rs:137`, `inner.split(',')`), so a comma between a regex's slashes ends the predicate there. The same pattern alone, outside `all(`, parses.

That rules out a counted quantifier (`/x{2,3}/`) and any pattern over comma-separated data, in exactly the shape `references/verifies.md` teaches for a deliverable file: `all(exists <path>, contains <path> <marker>)`. The refusal names the half-regex and never says a comma did it.

**What would settle it.** Split on the commas that sit outside a `/…/` pair, so a regex keeps its own. If the split stays as it is, the refusal says a comma inside a regex ends the predicate, and `references/verifies.md` says the same under Regexes.

Not fixed here: mw-hqrrc5r is demo and README work, and the draft uses a literal instead.

## log
- 2026-11-17T20:22Z created
- 2026-12-02T20:41Z open→doing — claimed by claude (502a8e67-ffdf-4aa0-98cf-5875cf77a1eb)
- 2026-12-02T20:52Z doing→done — verify exit 0 @ a9a7b29+18

## comments
- 2026-12-02T20:46Z [claude (502a8e67-ffdf-4aa0-98cf-5875cf77a1eb)] `verify_dsl::split_all` splits the inside of `all(…)` on the commas outside a pattern. A pattern opens at a `/` that starts the third token of a `contains` or `lacks` and ends at the next `/` that a comma or the end of the list follows; a backslash takes the character after it. `verify_dsl::all_keeps_a_comma_inside_a_regex` was red on the report's own refusal ("regex needs both / delimiters: /^1048576") and is green; it also failed with backslash escapes ignored and with any slash ending a pattern. Checked against real data: copies of the 19 stores under the code root hold 979 `all(…)` verifies, 793 with a regex arm, and `lint` reports the same `verify-malformed` findings with this build as with v0.5.3 (two in leras, both quoted literals). The corpus golden is unchanged. The example `references/verifies.md` now teaches was run verbatim on a scratch store: red before the file, green after. One thing it does not catch: a pattern left open before another pattern, `all(contains f /abc, contains g /def/)`, now parses as one `contains` whose regex is `abc, contains g /def`, where it used to be refused. It can never match, so the task shows red at `start` and `close`, not at filing.
