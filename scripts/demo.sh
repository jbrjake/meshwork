#!/usr/bin/env bash
# The 60-second demo: the README's quick-start loop on a scratch repo, one
# command, zero network. Run from a clone: ./scripts/demo.sh
# Each task closes on a check of what its work wrote: the repro on the log
# its run leaves, the fix on its test. The project under the demo is the
# crate in scripts/demo-engine/, so cargo has to be on PATH.
# Binary resolution: $MESHWORK_BIN > target/release > target/debug >
# the repo-pinned version > meshwork on PATH.
set -euo pipefail
cd "$(dirname "$0")/.."
ENGINE=$PWD/scripts/demo-engine

if [[ -n "${MESHWORK_BIN:-}" ]]; then BIN=$MESHWORK_BIN
elif [[ -x target/release/meshwork ]]; then BIN=$PWD/target/release/meshwork
elif [[ -x target/debug/meshwork ]]; then BIN=$PWD/target/debug/meshwork
elif [[ -f .meshwork-version && -x ~/.meshwork/versions/$(cat .meshwork-version)/meshwork ]]; then
  BIN=~/.meshwork/versions/$(cat .meshwork-version)/meshwork
elif command -v meshwork >/dev/null; then BIN=$(command -v meshwork)
else
  echo "demo: no meshwork binary — cargo build, or set MESHWORK_BIN" >&2
  exit 1
fi
if ! command -v cargo >/dev/null; then
  echo "demo: no cargo on PATH — the repro and the fix run the tests of scripts/demo-engine" >&2
  exit 1
fi

DEMO=$(mktemp -d)
trap 'rm -rf "$DEMO"' EXIT
cd "$DEMO"
git init -q demo && cd demo
git config user.name "Demo" && git config user.email demo@example.invalid
git config commit.gpgsign false
# The project under the demo: an engine whose spill path stalls. Its build
# stays inside the scratch repo, whatever target directory the caller uses.
unset CARGO_TARGET_DIR
cp "$ENGINE/Cargo.toml" "$ENGINE/.gitignore" . && cp -R "$ENGINE/src" .
git add -A && git commit -qm "feat(engine): spill path"

# Echo a command the way it would be typed: an argument with a space or a
# shell metacharacter in it is double-quoted.
show() {
  local a line=
  for a; do
    if [[ $a =~ [^A-Za-z0-9_./:=@%+,-] ]]; then line+=" \"$a\""; else line+=" $a"; fi
  done
  printf '\n$%s\n' "$line"
}
run() { show meshwork "$@"; "$BIN" "$@"; }
# `add` prints the new id on its first line; MINTED keeps it for later steps.
mint() {
  local out
  show meshwork "$@"
  out=$("$BIN" "$@")
  printf '%s\n' "$out"
  MINTED=${out%%$'\n'*}
}
# A close meshwork has to refuse: the demo stops if it goes through.
refused() {
  show meshwork "$@"
  if "$BIN" "$@"; then
    echo "demo: meshwork $* went through; it should have been refused" >&2
    exit 1
  fi
}
# A shell line, shown as typed and run by bash, that has to exit with $1.
shell() {
  local want=$1 line=$2 rc=0
  printf '\n$ %s\n' "$line"
  bash -c "$line" || rc=$?
  if [[ $rc -ne $want ]]; then
    echo "demo: \`$line\` exited $rc, not $want" >&2
    exit 1
  fi
}

run init
mint add "Reproduce the 600M-row spill cliff" --cat engine/spill \
  --verify "all(exists repro.log, contains repro.log /cliff at [0-9]+ rows/)"
REPRO=$MINTED
mint add "Fix spill batch sizing" --cat engine/spill --needs "$REPRO" \
  --verify "run cargo test spill::batch"
FIX=$MINTED
shell 0 'git add docs/meshwork && git commit -qm "chore(store): file the spill work"'
run prime

# Nothing has written the log, so the repro cannot close yet.
refused close "$REPRO"

# The repro is a failing test. Its run writes the log, and exit 101 is the
# cliff reproducing.
run start "$REPRO" --as demo
shell 101 'cargo test spill::cliff > repro.log 2>&1'
shell 0 'grep "cliff at" repro.log'
run comment "$REPRO" --as demo \
  "repro.log: ingest stalls at 600M rows at every batch size from 16k to 1M, so it is the governor's wakeup interval, not batch sizing"
run close "$REPRO"
run ready

# The fix: wake the governor before the buffer fills. Its test goes green,
# the change is committed, and the close runs that test.
run start "$FIX" --as demo
shell 0 'mkdir -p config && echo "wakeup_ms = 250" > config/engine.toml'
shell 0 'git add config repro.log && git commit -qm "fix(spill): wake the governor every 250ms"'
run close "$FIX"

run q "SELECT category, status, count(*) AS n FROM tasks GROUP BY category, status ORDER BY status"
shell 0 "cat docs/meshwork/archive/$REPRO-*.md"

printf '\ndemo: done — the scratch repo is deleted on exit; your repo was never touched.\n'
