#!/usr/bin/env bash
# Smoke gate (pre-commit, seconds): file caps, format, fast unit tests. Quiet on success (baseline rule).
set -u
cd "$(dirname "$0")/.."
if ! command -v cargo >/dev/null 2>&1; then echo "smoke: SKIP (no cargo on this machine)"; exit 0; fi

./scripts/check-file-length.sh || exit 1

# Skill budget (bytes, MW-D5 doctrine): SKILL.md's body loads whole into
# context on trigger; references/ load on demand and are exempt. The YAML
# frontmatter is read by Claude Code, never by the model (the Skill tool
# strips it; `allowed-tools` is a permission list), so the budget measures
# the body: everything after the closing `---`.
SKILL=.claude/skills/meshwork/SKILL.md
if [[ -f $SKILL ]]; then
  B=$(awk 'NR==1 && $0=="---" {fm=1; next} fm && $0=="---" {fm=0; next} !fm' "$SKILL" | wc -c)
  [[ $B -le 8192 ]] || { echo "smoke: FAIL $SKILL body ${B}B > 8192B skill budget"; exit 1; }
fi
# Release-consistency guards (2026-08-14 incidents): every version the repo
# states must be derived or gate-checked — stale hardcodes shipped in
# v0.1.1..v0.3.1 (install.md pin, plugin.json manifest).
INSTALL=.claude/skills/meshwork/references/install.md
if [[ -f $INSTALL ]] && grep -qE '^echo "v[0-9]' "$INSTALL"; then
  echo "smoke: FAIL $INSTALL hardcodes a release pin — resolve via gh release view"; exit 1
fi
PLUGIN=.claude-plugin/plugin.json
if [[ -f $PLUGIN ]]; then
  PV=$(grep -m1 '"version"' "$PLUGIN" | sed 's/[^0-9.]//g')
  CV=$(grep -m1 '^version' Cargo.toml | sed 's/[^0-9.]//g')
  [[ $PV == "$CV" ]] || { echo "smoke: FAIL plugin.json version $PV != Cargo.toml $CV"; exit 1; }
fi
# README's pin example (`echo "vX.Y.Z" > .meshwork-version`) is stamped by
# cut-release.sh like the manifest; it sat at v0.2.0 through three releases.
RV=$(grep -m1 -E '^echo "v[0-9]+\.[0-9]+\.[0-9]+" > \.meshwork-version' README.md | grep -oE 'v[0-9]+\.[0-9]+\.[0-9]+' | head -1 | sed 's/^v//')
CV=$(grep -m1 '^version' Cargo.toml | sed 's/[^0-9.]//g')
[[ $RV == "$CV" ]] || { echo "smoke: FAIL README pin example v$RV != Cargo.toml $CV"; exit 1; }

cargo fmt --all -- --check >/dev/null 2>&1 || { echo "smoke: FAIL formatting (run: cargo fmt)"; exit 1; }

# Fast unit tier only (unit tests live in src/ modules of the library; the binary's harness
# rides along). No RUSTFLAGS here: `.cargo/config.toml` sets -D warnings for every build, and
# a flag exported by a script would keep a second copy of the dep cache.
OUT=$(cargo test --lib --bins 2>&1); RC=$?
if [[ $RC -ne 0 ]]; then
  echo "smoke: FAIL tests"
  printf '%s\n' "$OUT" | grep -E 'FAILED|panicked|error\[|test .* \.\.\. FAIL' | head -20
  exit 1
fi
N=$(printf '%s' "$OUT" | grep -Eo '[0-9]+ passed' | awk '{s+=$1} END {print s+0}')
# A tier that ran nothing proved nothing — the vacuity the verify DSL refuses for
# `run cargo test` holds here too.
[[ $N -gt 0 ]] || { echo "smoke: FAIL 0 tests ran — the fast tier is vacuous"; exit 1; }
echo "smoke: OK ($N tests)"
