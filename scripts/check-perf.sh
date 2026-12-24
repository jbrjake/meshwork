#!/usr/bin/env bash
# check-perf.sh — the reseed of bench-baseline.json, and gate §7's tests run
# on their own. It holds nothing: the walls are the tests' (tests/suite/perf.rs,
# decided in tests/suite/perf_wall.rs), and the gate runs them.
#
#   ./scripts/check-perf.sh                     each test's count beside its row
#   UPDATE_BASELINE=1 ./scripts/check-perf.sh   reseed, then review the diff
#
# A reseed gives every test the count this run read: the lowest of its seven
# runs, which load does not move. The reference's time is the one row that
# needs a quiet machine, and it is a floor the machine cannot beat, so a
# reseed keeps the lower of the file's time and this run's. On a machine
# that is new or slower, delete the reference_us row first. bench-baseline.json
# is data, reviewed like code.
set -euo pipefail
cd "$(dirname "$0")/.."

# Serial: the timed tests must not contend with each other for the CPU.
# Under UPDATE_BASELINE=1 the tests take their counts and hold none of them;
# the wall-clock budgets are judged either way.
out=$(cargo test --release -- --ignored --nocapture --test-threads=1 perf:: 2>&1) || {
  echo "$out" | grep -E -A3 'panicked|^error' | head -40
  echo "check-perf: perf tests FAILED"
  exit 1
}
# --nocapture interleaves a test's stdout with the harness's own line, so
# a marker is matched wherever it lands, never anchored to a line start.
if ! echo "$out" | grep -q 'perf-count '; then
  echo "check-perf: no perf-count lines — instruction counts are read on macOS only"
  exit 1
fi
echo "$out" | sed -n 's/.*perf-not-judged /check-perf: wall-clock not judged: /p'

if [ "${UPDATE_BASELINE:-}" != "1" ]; then
  echo "$out" | grep -o 'perf-count [A-Za-z0-9_]* [0-9]* [0-9.]*x' \
    | awk '{ printf "check-perf: %s %s instructions, %s its row (the wall is 1.5x)\n", $2, $3, $4 }'
  echo "$out" | grep -o 'perf-reference [A-Za-z0-9_]* [0-9]* [0-9.]*x' \
    | awk '{ printf "check-perf: %s reference %sus, %s its row (over 1.1x reads the machine as loaded)\n", $2, $3, $4 }'
  exit 0
fi

echo "$out" | python3 -c '
import json, re, sys

out = sys.stdin.read()
counts = {name: int(n) for name, n in re.findall(r"perf-count (\w+) (\d+)", out)}
read = min(int(us) for _, us in re.findall(r"perf-reference (\w+) (\d+)", out))
try:
    kept = json.load(open("bench-baseline.json")).get("reference_us")
except (OSError, ValueError):
    kept = None
if isinstance(kept, int) and kept <= read:
    reference = kept
    print(f"check-perf: reference kept at {kept}us (this run read {read}us)")
else:
    reference = read
    print(f"check-perf: reference set to {read}us (the file had {kept})")
rows = {"instructions": dict(sorted(counts.items())), "reference_us": reference}
open("bench-baseline.json", "w").write(json.dumps(rows, indent=2) + "\n")
'
echo "check-perf: baseline reseeded — review the diff before committing"
cat bench-baseline.json
