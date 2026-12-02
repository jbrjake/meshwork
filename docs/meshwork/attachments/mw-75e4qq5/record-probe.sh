#!/usr/bin/env bash
# Probes `story/replay.sh --record` against local bare remotes. Nothing leaves
# the scratch dir: every https://github.com/jbrjake/ URL is rewritten to a
# bare repo under it, credentials are switched off, and every `git push` the
# run makes is logged.
#
#   record-probe.sh <scratch-dir> refuse|record
#
# refuse: the remotes hold the recorded story, so --record must refuse.
# record: the app and the library sit at day 0, so --record must play, and
#         every ref must move forward only.
set -euo pipefail

S=$1 PHASE=$2
CODE=/Users/jonr/Documents/code
PF=meshwork-demo-notes-portfolio CLI=meshwork-demo-notes-cli SYNC=meshwork-demo-notes-sync
SRC=$CODE/$PF

case $S in
  /private/tmp/claude-501/*/scratchpad/?*) ;;
  *) echo "probe: $S is not under the scratchpad" >&2; exit 2 ;;
esac
rm -rf "$S"
mkdir -p "$S/remotes" "$S/work" "$S/tmp" "$S/bin"

REAL_GIT=$(command -v git)
export PROBE_PUSH_LOG=$S/pushes.log
: >"$PROBE_PUSH_LOG"
printf '#!/bin/sh\ncase " $* " in *" push "*) printf "%%s\\n" "$*" >>"$PROBE_PUSH_LOG" ;; esac\nexec %s "$@"\n' "$REAL_GIT" >"$S/bin/git"
chmod +x "$S/bin/git"

for repo in "$PF" "$CLI" "$SYNC"; do
  "$REAL_GIT" clone -q --bare "$CODE/$repo" "$S/remotes/$repo.git"
  "$REAL_GIT" -C "$S/remotes/$repo.git" update-ref refs/probe/marker HEAD
done

if [ "$PHASE" = record ]; then
  for repo in "$CLI" "$SYNC"; do
    bare=$S/remotes/$repo.git
    "$REAL_GIT" -C "$bare" update-ref refs/heads/main "$("$REAL_GIT" -C "$bare" rev-parse 'story/0-day0^{commit}')"
    for ref in $("$REAL_GIT" -C "$bare" tag -l 'story/[123]-*' v0.2.0); do
      "$REAL_GIT" -C "$bare" tag -d "$ref" >/dev/null
    done
  done
fi

# The checkout --record runs from: clean, at its origin's main, carrying the
# replay under test.
"$REAL_GIT" clone -q "$S/remotes/$PF.git" "$S/work/$PF"
cp "$SRC/story/replay.sh" "$S/work/$PF/story/replay.sh"
cp -R "$SRC/story/patches/." "$S/work/$PF/story/patches/"
cp -R "$SRC/story/text/." "$S/work/$PF/story/text/"
"$REAL_GIT" -C "$S/work/$PF" add -A story
if ! "$REAL_GIT" -C "$S/work/$PF" diff --cached --quiet; then
  "$REAL_GIT" -C "$S/work/$PF" commit -q -m "probe: the replay under test"
  "$REAL_GIT" -C "$S/work/$PF" push -q origin main
fi

export PATH=$S/bin:$PATH
export GIT_CONFIG_COUNT=2
export GIT_CONFIG_KEY_0="url.$S/remotes/.insteadOf" GIT_CONFIG_VALUE_0="https://github.com/jbrjake/"
export GIT_CONFIG_KEY_1=credential.helper GIT_CONFIG_VALUE_1=
export GIT_TERMINAL_PROMPT=0 GIT_ASKPASS=/usr/bin/false
export CARGO_NET_GIT_FETCH_WITH_CLI=true CARGO_HOME=$S/cargo-home
export TMPDIR=$S/tmp

# The redirect must be in force before anything that pushes runs.
for repo in "$PF" "$CLI" "$SYNC"; do
  want=$("$REAL_GIT" -C "$S/remotes/$repo.git" rev-parse refs/probe/marker)
  got=$(git ls-remote "https://github.com/jbrjake/$repo.git" refs/probe/marker | cut -f1)
  [ -n "$got" ] && [ "$want" = "$got" ] || { echo "probe: $repo is not redirected to scratch" >&2; exit 2; }
done
echo "probe: all three remotes resolve to $S/remotes"

snapshot() {
  local repo
  for repo in "$PF" "$CLI" "$SYNC"; do
    "$REAL_GIT" -C "$S/remotes/$repo.git" for-each-ref --format="$repo %(refname) %(objectname)"
  done
}
snapshot >"$S/refs.before"

rc=0
"$S/work/$PF/story/replay.sh" --record >"$S/run.log" 2>&1 || rc=$?
snapshot >"$S/refs.after"
echo "probe: --record exit $rc"

fail=0
if [ "$PHASE" = refuse ]; then
  [ "$rc" -eq 1 ] || { echo "FAIL: expected exit 1"; fail=1; }
  grep -qF -- "is already past day 0 on GitHub; --record plays only onto a repo at story/0-day0" "$S/run.log" ||
    { echo "FAIL: the refusal line is missing"; fail=1; }
  cmp -s "$S/refs.before" "$S/refs.after" || { echo "FAIL: a refused run moved a ref"; fail=1; }
  [ ! -s "$PROBE_PUSH_LOG" ] || { echo "FAIL: a refused run pushed"; fail=1; }
else
  [ "$rc" -eq 0 ] || { echo "FAIL: expected exit 0"; fail=1; }
  # Every ref that was there is still there, and each moved forward or not at all.
  while read -r repo ref old; do
    new=$(awk -v r="$repo" -v f="$ref" '$1==r && $2==f {print $3}' "$S/refs.after")
    if [ -z "$new" ]; then echo "FAIL: $repo lost $ref"; fail=1; continue; fi
    [ "$new" = "$old" ] && continue
    case $ref in
      refs/heads/*)
        "$REAL_GIT" -C "$S/remotes/$repo.git" merge-base --is-ancestor "$old" "$new" ||
          { echo "FAIL: $repo $ref was rewritten, $old is not under $new"; fail=1; } ;;
      *) echo "FAIL: $repo $ref moved"; fail=1 ;;
    esac
  done <"$S/refs.before"
  [ -s "$PROBE_PUSH_LOG" ] || { echo "FAIL: a recording pushed nothing"; fail=1; }
fi
if grep -n -E -e '(^| )(-f|--force[a-z-]*|--delete|-d|--mirror|--prune)( |$)|(^| )[+:][^ ]' "$PROBE_PUSH_LOG"; then
  echo "FAIL: a push carried a force, a delete or a + refspec"; fail=1
fi
echo "--- every push the run made:"
cat "$PROBE_PUSH_LOG"
echo "--- refs that changed:"
diff "$S/refs.before" "$S/refs.after" || true
[ "$fail" -eq 0 ] && echo "probe: $PHASE OK" || { echo "probe: $PHASE FAILED"; exit 1; }
