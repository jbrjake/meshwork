#!/usr/bin/env bash
# preflight.sh — the pre-release pass, run before the director says the word and
# scripts/cut-release.sh runs. It makes the checks the gate cannot: the gate has no
# network, one build of the binary and one repo, and a release meets all three.
#
#   ./scripts/preflight.sh [vX.Y.Z] [--offline] [--no-gate]
#
# vX.Y.Z defaults to the one notes file under docs/release-notes/ that has no tag.
# --offline skips what needs the network, loudly. --no-gate skips ./verify_meshwork.sh.
# MESHWORK_BIN names a build to check in place of target/debug/meshwork, built here.
#
# House pattern (verify_meshwork.sh): numbered sections, each line PASS, FAIL or
# SKIP(reason). A FAIL is a machine's finding and the exit code. The checks that want
# a reader are printed last, every run. It cuts nothing, tags nothing, pushes nothing
# and writes nothing git tracks: scratch work lives under a temporary directory, and
# other repos are only read.
set -u
cd "$(dirname "$0")/.." || exit 1
ROOT=$PWD
REPO=jbrjake/meshwork
# Every repo a release is seen through: this one, the demo the README points at, the
# marketplace the install line names.
GH_REPOS="$REPO jbrjake/meshwork-demo-notes-portfolio jbrjake/meshwork-demo-notes-app jbrjake/meshwork-demo-notes-sync jbrjake/claude-plugin-marketplace"
# Where the adopters' checkouts are: the directory this repo sits in.
ADOPTERS=${PREFLIGHT_ADOPTERS:-$ROOT/..}

NEXT='' OFFLINE=0 GATE=1
for arg in "$@"; do
  case $arg in
    --offline) OFFLINE=1 ;;
    --no-gate) GATE=0 ;;
    v[0-9]*) NEXT=$arg ;;
    *) echo "usage: scripts/preflight.sh [vX.Y.Z] [--offline] [--no-gate]"; exit 2 ;;
  esac
done

FAILURES=0 SKIPS=0
section() { printf '\n== §%s %s\n' "$1" "$2"; }
pass() { printf '   PASS %s\n' "$1"; }
fail() { printf '   FAIL %s\n' "$1"; FAILURES=$((FAILURES + 1)); }
skip() { printf '   SKIP %s\n' "$1"; SKIPS=$((SKIPS + 1)); }
note() { printf '        %s\n' "$1"; }
runs() { [[ -x $1 ]] && "$1" --help >/dev/null 2>&1 </dev/null; }

S=$(mktemp -d "${TMPDIR:-/tmp}/meshwork-preflight.XXXXXX")
trap 'rm -rf "$S"' EXIT

# ------------------------------------------------- §1 the tree and the version
section 1 "the tree and the version cut-release.sh will stamp"
DIRTY=$(git status --porcelain)
if [[ -z $DIRTY ]]; then pass "working tree clean"; else
  fail "working tree is not clean, and cut-release.sh refuses one ($(printf '%s\n' "$DIRTY" | wc -l | tr -d ' ') paths)"
  printf '%s\n' "$DIRTY" | head -6 | sed 's/^/        /'
fi
LAST=$(git tag -l 'v[0-9]*' --sort=-v:refname | head -1)
CV=v$(grep -m1 '^version' Cargo.toml | sed 's/[^0-9.]//g')
if [[ $CV == "$LAST" ]]; then pass "Cargo.toml is at the last tag, $LAST"; else
  fail "Cargo.toml says $CV and the last tag is $LAST — the stamp is cut-release.sh's to make"
fi
if [[ -z $NEXT ]]; then
  for f in docs/release-notes/RELEASE-NOTES-v*.md; do
    t=${f##*RELEASE-NOTES-}; t=${t%.md}
    [[ -z $(git tag -l "$t") ]] && NEXT="${NEXT:+$NEXT }$t"
  done
fi
NOTES=docs/release-notes/RELEASE-NOTES-$NEXT.md
if [[ -z $NEXT || $NEXT == *" "* || ! -f $NOTES ]]; then
  fail "no one release to check: notes without a tag are [${NEXT:-none}] — draft docs/release-notes/RELEASE-NOTES-vX.Y.Z.md, or name the version"
  echo; echo "preflight: stopped at §1 — every later check reads the notes for the next version"; exit 1
fi
if [[ $NEXT != "$LAST" && $(printf '%s\n%s\n' "$LAST" "$NEXT" | sort -V | tail -1) == "$NEXT" ]]; then
  pass "the next release is $NEXT, after $LAST, and its notes are $NOTES"
else fail "$NEXT does not come after the last tag, $LAST"; fi
if git ls-files --error-unmatch "$NOTES" >/dev/null 2>&1 && [[ -z $(git status --porcelain -- "$NOTES") ]]; then
  pass "the notes are committed"
else fail "$NOTES is not committed as it reads — release.yml publishes the file in the tag"; fi

# ------------------------------------------------- §2 the two binaries
section 2 "this build, and the last release as an adopter fetches it"
case $(uname -sm) in
  "Darwin arm64") TARGET=aarch64-apple-darwin ;;
  "Linux aarch64") TARGET=aarch64-unknown-linux-gnu ;;
  "Linux x86_64") TARGET=x86_64-unknown-linux-gnu ;;
  *) TARGET= ;;
esac
NEW=${MESHWORK_BIN:-$ROOT/target/debug/meshwork}
if [[ -n ${MESHWORK_BIN:-} ]] && runs "$NEW"; then pass "this build: MESHWORK_BIN, $NEW"
elif [[ -z ${MESHWORK_BIN:-} ]] && cargo build --quiet 2>"$S/build.err" && runs "$NEW"; then
  pass "this build: target/debug/meshwork at $(git rev-parse --short HEAD)"
else
  fail "no build to check: ${MESHWORK_BIN:-cargo build}"; tail -5 "$S/build.err" 2>/dev/null | sed 's/^/        /'
  echo; echo "preflight: stopped at §2 — every later check runs this build"; exit 1
fi

# The text an adopter pastes, run as written against the published release: only the
# home directory and the target triple are this machine's. $1 names the scratch, $2
# is the snippet.
paste_and_run() {
  mkdir -p "$S/$1/home" "$S/$1/repo"
  (cd "$S/$1/repo" && git init -q . && HOME="$S/$1/home" bash -euo pipefail -c "$2") >"$S/$1/out" 2>&1
}
OLD=
if [[ $OFFLINE -eq 1 || -z $TARGET ]]; then
  skip "the README's and the skill's install text against the published $LAST ($([[ -z $TARGET ]] && echo "no release binary for $(uname -sm)" || echo offline))"
  if runs "$HOME/.meshwork/versions/$LAST/meshwork"; then OLD=$HOME/.meshwork/versions/$LAST/meshwork; fi
else
  SNIP=$(awk '/^echo "v[0-9.]+" > \.meshwork-version/{p=1} p{print} p && /^"\$DEST\/meshwork" --help/{exit}' README.md)
  if [[ -n $SNIP ]] && paste_and_run readme "${SNIP//aarch64-apple-darwin/$TARGET}" \
    && runs "$S/readme/home/.meshwork/versions/$LAST/meshwork"; then
    pass "README.md's install text fetches $LAST and it runs"
  else fail "README.md's install text did not leave a running $LAST"; tail -4 "$S/readme/out" 2>/dev/null | sed 's/^/        /'; fi

  INSTALL=.claude/skills/meshwork/references/install.md
  SNIP=$(awk '/^sed -n .*plugin\.json/{p=1} p{print} p && /meshwork \$VER ready/{exit}' "$INSTALL")
  SNIP=${SNIP//<skill base directory>/$ROOT/.claude/skills/meshwork}
  if [[ -n $SNIP ]] && paste_and_run skill "${SNIP//TARGET=aarch64-apple-darwin/TARGET=$TARGET}" \
    && grep -qx "meshwork $LAST ready" "$S/skill/out"; then
    pass "install.md's install text reads the pin from the plugin manifest, fetches $LAST and it runs"
    OLD=$S/skill/home/.meshwork/versions/$LAST/meshwork
    # The rest of the adoption: the store, the shim, a task through the shim.
    if (cd "$S/skill/repo" && export HOME="$S/skill/home" \
      && ~/.meshwork/versions/"$(cat .meshwork-version)"/meshwork init \
      && docs/meshwork/meshwork add "File a task through the shim" --verify "exists done.txt" \
      && docs/meshwork/meshwork ready | grep -q "File a task through the shim") >"$S/skill/init.out" 2>&1; then
      pass "init on the fetched $LAST writes a store and a shim that files and lists a task"
    else fail "the adoption steps after the fetch"; tail -4 "$S/skill/init.out" | sed 's/^/        /'; fi
  else fail "install.md's install text did not print 'meshwork $LAST ready'"; tail -4 "$S/skill/out" 2>/dev/null | sed 's/^/        /'; fi
fi

# ------------------------------------------------- §3 the notes
section 3 "the notes for $NEXT"
if [[ $(head -1 "$NOTES") == "# meshwork $NEXT" ]]; then pass "title names $NEXT"; else fail "first line is not '# meshwork $NEXT'"; fi
FOOT=$(tail -1 docs/release-notes/TEMPLATE.md | sed "s/vX\.Y\.Z/$NEXT/g")
if grep -qxF "$FOOT" "$NOTES"; then pass "the template's install line, for $NEXT"; else fail "the template's last line is missing or names another version"; fi
CITES=$(grep -noE '(^|[^a-z])mw-[0-9a-z]{4,}|MW-[A-Z][0-9]+|§|DESIGN-meshwork|TRACE\.md' "$NOTES")
if [[ -z $CITES ]]; then pass "no task ids, requirement ids or design citations"; else
  fail "the notes cite the repo's internals (line:what):"; printf '%s\n' "$CITES" | head -5 | sed 's/^/        /'
fi
BAD=
while read -r url; do
  [[ -z $url ]] && continue
  rest=${url#*"/blob/"}; ref=${rest%%/*}; path=${rest#*/}; path=${path%%#*}
  [[ $ref == "$NEXT" ]] || BAD="$BAD$url names $ref, never $NEXT"$'\n'
  git ls-files --error-unmatch "$path" >/dev/null 2>&1 || BAD="$BAD$path is not a tracked file"$'\n'
done < <(grep -oE "https://github\.com/$REPO/blob/[^)\" ]+" "$NOTES" | sort -u)
if [[ -z $BAD ]]; then pass "every link into this repo names $NEXT and a tracked file"; else
  fail "links that will not resolve at the tag:"; printf '%s' "$BAD" | sed 's/^/        /'
fi
BAD=
for doc in README.md "$NOTES"; do
  while read -r link; do
    path=${link#*"]("}; path=${path%")"}; path=${path%%#*}
    [[ -z $path || $path == http* || $path == mailto:* ]] && continue
    [[ -e $(dirname "$doc")/$path ]] && git ls-files --error-unmatch "$(dirname "$doc")/$path" >/dev/null 2>&1 \
      || BAD="$BAD$doc → $path"$'\n'
  done < <(grep -oE '\]\([^) ]+\)' "$doc")
done
if [[ -z $BAD ]]; then pass "every relative link in README.md and the notes is a tracked file"; else
  fail "relative links to nothing:"; printf '%s' "$BAD" | sed 's/^/        /'
fi

# Every verb and flag a binary's help names, one per line: "ready --cat", "portfolio q".
surface() {
  local bin=$1; shift
  local help; help=$("$bin" "$@" --help 2>/dev/null) || return 0
  printf '%s\n' "$help" | grep -oE '^ +(-[a-zA-Z], )?--[a-z][a-z-]*' | grep -oE -- '--[a-z-]+' \
    | grep -vE '^--(help|json|version)$' | while read -r f; do echo "${*:+$* }$f"; done
  printf '%s\n' "$help" | awk '/^Commands:/{c=1;next} /^[A-Z]/{c=0} c && $1!="help" && NF {print $1}' \
    | while read -r sub; do echo "${*:+$* }$sub"; surface "$bin" "$@" "$sub"; done
}
if [[ -z $OLD ]]; then skip "what the surface gained since $LAST: no $LAST binary on this machine"; else
  surface "$OLD" | sort -u >"$S/surface.old"; surface "$NEW" | sort -u >"$S/surface.new"
  GAINED=$(comm -13 "$S/surface.old" "$S/surface.new"); LOST=$(comm -23 "$S/surface.old" "$S/surface.new")
  UNNAMED=
  while read -r item; do
    [[ -z $item ]] && continue
    word=${item##* }
    grep -qE -- "(^|[^a-z-])${word}([^a-z-]|\$)" "$NOTES" || UNNAMED="$UNNAMED$item"$'\n'
  done <<<"$GAINED"
  N=$(printf '%s' "$GAINED" | grep -c .)
  if [[ -z $UNNAMED ]]; then pass "the notes name every verb and flag new since $LAST ($N)"; else
    fail "new since $LAST and absent from the notes:"; printf '%s' "$UNNAMED" | sed 's/^/        /'
  fi
  if [[ -z $LOST ]]; then pass "no verb or flag of $LAST is gone"; else
    fail "gone since $LAST — an adopter's scripts and habits break on these, and the notes must say what replaces each:"
    printf '%s\n' "$LOST" | sed 's/^/        /'
  fi
fi

# ------------------------------------------------- §4 across versions
section 4 "across versions: the stores adopters have, and the hook that moves them"
# "<errors> <codes…>" for the store in the current directory, or "unreadable".
lint_summary() {
  "$1" lint --json 2>/dev/null | python3 -c 'import json, sys
try:
    d = json.load(sys.stdin)["data"]
    print(d["errors"], " ".join(sorted({f["code"] for f in d["findings"]})))
except Exception:
    print("unreadable")'
}
if [[ -z $OLD ]]; then skip "every check of $LAST against this build: no $LAST binary on this machine"; else
  read -r OLD_ERR _ <<<"$(lint_summary "$OLD")"; read -r NEW_ERR _ <<<"$(lint_summary "$NEW")"
  if [[ $OLD_ERR == unreadable || $NEW_ERR == unreadable ]]; then fail "lint --json on this repo's store: $LAST $OLD_ERR, this build $NEW_ERR"
  elif [[ $OLD_ERR -le $NEW_ERR ]]; then pass "$LAST still reads the store this build writes (a portfolio holds both)"
  else fail "$LAST reports $OLD_ERR lint error(s) on this repo's store and this build $NEW_ERR — a repo still on $LAST cannot read a neighbour on $NEXT, and the notes must say so"; fi

  # The hook that moves a project: a store the last release made, brought to this build.
  U=$S/upgrade
  mkdir -p "$U/repo" "$U/home/.meshwork/versions/$LAST" "$U/home/.meshwork/versions/$NEXT" "$U/plugin/.claude-plugin"
  ln -s "$OLD" "$U/home/.meshwork/versions/$LAST/meshwork"; ln -s "$NEW" "$U/home/.meshwork/versions/$NEXT/meshwork"
  sed "s/\"version\": \".*\"/\"version\": \"${NEXT#v}\"/" .claude-plugin/plugin.json >"$U/plugin/.claude-plugin/plugin.json"
  cp -R hooks "$U/plugin/hooks"
  if (cd "$U/repo" && export HOME="$U/home" && git init -q . && echo "$LAST" >.meshwork-version \
    && ~/.meshwork/versions/"$LAST"/meshwork init && docs/meshwork/meshwork add "A task $LAST filed" --verify "exists done.txt") >"$U/setup.out" 2>&1 \
    && HOOK=$(cd "$U/repo" && HOME="$U/home" CLAUDE_PROJECT_DIR="$U/repo" CLAUDE_PLUGIN_ROOT="$U/plugin" "$U/plugin/hooks/session-start.sh" 2>&1) \
    && [[ $(printf '%s\n' "$HOOK" | head -1) == "meshwork: this project is now at $NEXT — "* ]] \
    && [[ $(cat "$U/repo/.meshwork-version") == "$NEXT" ]] && cmp -s hooks/meshwork "$U/repo/docs/meshwork/meshwork" \
    && printf '%s\n' "$HOOK" | grep -q "A task $LAST filed" \
    && (cd "$U/repo" && HOME="$U/home" docs/meshwork/meshwork lint >/dev/null 2>&1); then
    pass "the plugin hook moves a store $LAST made to $NEXT: pin, shim, a digest naming its task, a clean lint"
  else
    fail "the plugin hook on a store $LAST made — pin $(cat "$U/repo/.meshwork-version" 2>/dev/null), and the hook said:"
    { printf '%s\n' "${HOOK:-}" | head -3; [[ -n ${HOOK:-} ]] || tail -3 "$U/setup.out"; } 2>/dev/null | cut -c1-140 | sed 's/^/        /'
  fi

  # Each adopter's store, read in place by the release it pins and by this build. lint
  # without --fix writes nothing. shim-stale is left out: the hook rewrites the shim in
  # the step that brings the binary, so no adopter session meets it.
  SEEN=0 NEWCODES=
  for d in "$ADOPTERS"/*/; do
    d=${d%/}
    [[ -d $d/docs/meshwork && -f $d/.meshwork-version && $(cd "$d" && pwd -P) != "$ROOT" ]] || continue
    name=$(basename "$d"); pin=$(cat "$d/.meshwork-version"); pinned=$HOME/.meshwork/versions/$pin/meshwork
    if ! runs "$pinned"; then note "$name: pinned $pin is not on this machine — not compared"; continue; fi
    read -r A_ERR A_CODES <<<"$(cd "$d" && lint_summary "$pinned")"; read -r B_ERR B_CODES <<<"$(cd "$d" && lint_summary "$NEW")"
    if [[ $A_ERR == unreadable || $B_ERR == unreadable ]]; then
      if [[ $B_ERR == unreadable && $A_ERR != unreadable ]]; then fail "$name ($pin): this build cannot lint a store its own release can"
      else note "$name: $pin has no lint --json to compare against"; fi
      continue
    fi
    SEEN=$((SEEN + 1))
    [[ $B_ERR -le $A_ERR ]] || fail "$name ($pin): lint errors go from $A_ERR to $B_ERR on the upgrade — the gate of a repo that runs lint goes red"
    for code in $B_CODES; do
      [[ $code == shim-stale || " $A_CODES " == *" $code "* ]] || NEWCODES="$NEWCODES$code $name"$'\n'
    done
  done
  UNNAMED=
  for code in $(printf '%s' "$NEWCODES" | cut -d' ' -f1 | sort -u); do
    grep -qF -- "$code" "$NOTES" || UNNAMED="$UNNAMED$code — $(printf '%s' "$NEWCODES" | grep "^$code " | cut -d' ' -f2 | tr '\n' ' ')"$'\n'
  done
  if [[ $SEEN -eq 0 ]]; then skip "no adopter checkout under $ADOPTERS has its pinned release on this machine"
  elif [[ -z $UNNAMED ]]; then pass "$SEEN adopter stores: every lint code the upgrade newly shows them is named in the notes ($(printf '%s' "$NEWCODES" | cut -d' ' -f1 | sort -u | tr '\n' ' '))"
  else fail "lint codes adopters will newly see that the notes never name (code — repos):"; printf '%s' "$UNNAMED" | sed 's/^/        /'; fi
fi

# ------------------------------------------------- §5 the release pipeline
section 5 "the release pipeline and the plugin"
BAD=
for t in $(grep -oE 'target=[a-z0-9_-]+' hooks/session-start.sh | cut -d= -f2) \
  $(grep -ohE 'meshwork-\$VER-[a-z0-9_-]+' README.md .claude/skills/meshwork/references/install.md | sed 's/meshwork-\$VER-//'); do
  for wf in release warm-cache; do
    grep -q "target: $t\$" ".github/workflows/$wf.yml" || BAD="$BAD$t is fetched and $wf.yml does not build it"$'\n'
  done
done
if [[ -z $BAD ]]; then pass "every target the hook, the README and install.md fetch is one release.yml builds"; else
  fail "targets fetched and never built:"; printf '%s' "$BAD" | sort -u | sed 's/^/        /'
fi
UNPINNED=$(grep -nE '^\s*-?\s*uses:' .github/workflows/*.yml | grep -vE '@[0-9a-f]{40}( |$)')
if [[ -z $UNPINNED ]]; then pass "every action is pinned by commit SHA"; else
  fail "actions not pinned by SHA:"; printf '%s\n' "$UNPINNED" | cut -c1-120 | sed 's/^/        /'
fi
if ! command -v claude >/dev/null 2>&1; then skip "claude plugin validate: no claude on PATH"
elif claude plugin validate "$ROOT" >"$S/validate.out" 2>&1; then pass "claude plugin validate ($(grep -cE '^ +❯ [^:]+: ' "$S/validate.out") notes, none an error)"
else fail "claude plugin validate:"; grep -A2 '✘' "$S/validate.out" | grep . | head -4 | cut -c1-140 | sed 's/^/        /'; fi

# ------------------------------------------------- §6 the store
section 6 "this repo's store"
if "$NEW" lint >/dev/null 2>&1; then pass "lint"; else fail "lint reports errors"; fi
count() { "$NEW" q "SELECT count(*) AS n FROM tasks WHERE $1" 2>/dev/null | sed -n 2p; }
OPEN=$(count "status='open'"); DOING=$(count "status='doing'"); BLOCKED=$(count "status='blocked'")
ASKED=$(count "status='blocked' AND director_question IS NOT NULL")
QUEUE="$OPEN open, $DOING doing, $BLOCKED blocked ($ASKED on a question for the director)"
if [[ $((OPEN + DOING + BLOCKED)) -eq 0 ]]; then pass "the queue is empty"; else note "the queue: $QUEUE — the reader's check 5"; fi

# ------------------------------------------------- §7 GitHub
section 7 "GitHub"
if [[ $OFFLINE -eq 1 ]]; then skip "every GitHub check (offline)"
elif ! gh auth status >/dev/null 2>&1; then skip "every GitHub check: gh is absent or not signed in"
else
  for r in $GH_REPOS; do
    RUNS=$(gh run list -R "$r" --limit 40 --json workflowName,status,conclusion,createdAt \
      --jq 'group_by(.workflowName) | map(max_by(.createdAt)) | .[] | "\(.workflowName) \(.status) \(.conclusion)"' 2>&1) \
      || { fail "$r: could not list workflow runs — $RUNS"; continue; }
    RED=$(printf '%s\n' "$RUNS" | grep -v ' completed success$' | grep .)
    if [[ -z $RUNS ]]; then pass "$r: no workflows, nothing to be red"
    elif [[ -z $RED ]]; then pass "$r: the latest run of each workflow is green ($(printf '%s\n' "$RUNS" | cut -d' ' -f1 | tr '\n' ' '))"
    else fail "$r: latest runs not green:"; printf '%s\n' "$RED" | sed 's/^/        /'; fi
  done
  REL=$(gh api "repos/$REPO/releases/latest" --jq '"\(.tag_name) \(.draft) \(.prerelease) \([.assets[].name] | join(","))"' 2>&1)
  read -r R_TAG R_DRAFT R_PRE R_ASSETS <<<"$REL"
  MISSING=
  for t in $(grep -oE 'target: [a-z0-9_-]+' .github/workflows/release.yml | cut -d' ' -f2); do
    a=meshwork-$LAST-$t.$([[ $t == *windows* ]] && echo zip || echo tar.gz)
    [[ ",$R_ASSETS," == *",$a,"* ]] || MISSING="$MISSING $a"
  done
  [[ ",$R_ASSETS," == *",meshwork-skill-$LAST.tar.gz,"* ]] || MISSING="$MISSING meshwork-skill-$LAST.tar.gz"
  if [[ $R_TAG == "$LAST" && $R_DRAFT == false && $R_PRE == false && -z $MISSING ]]; then
    pass "the latest release is $LAST, published, with every asset release.yml builds"
  else fail "the latest release: tag $R_TAG (want $LAST), draft $R_DRAFT, prerelease $R_PRE, missing:${MISSING:- nothing}"; fi
  DRAFTS=$(gh api "repos/$REPO/releases" --jq '[.[] | select(.draft) | .tag_name] | join(" ")' 2>/dev/null)
  if [[ -z $DRAFTS ]]; then pass "no release sits in draft"; else fail "releases in draft: $DRAFTS (gh release edit <tag> --draft=false)"; fi

  # The tag build is the first build of this code on Linux and Windows unless main was
  # built there first, and it publishes the release before it compiles anything.
  HEAD_SHA=$(git rev-parse HEAD); REMOTE_SHA=$(gh api "repos/$REPO/commits/main" --jq .sha 2>/dev/null)
  if [[ $REMOTE_SHA != "$HEAD_SHA" ]]; then
    AHEAD=$(git rev-list --count "$REMOTE_SHA..HEAD" 2>/dev/null || echo "?")
    fail "GitHub has never built this code: main there is ${REMOTE_SHA:0:7}, $AHEAD commits behind — push main, let warm-cache build all four targets, run this again"
  elif [[ $(gh run list -R "$REPO" --workflow warm-cache --commit "$HEAD_SHA" --json conclusion --jq 'map(select(.conclusion=="success")) | length' 2>/dev/null) -ge 1 ]]; then
    pass "warm-cache built ${HEAD_SHA:0:7} green on every target"
  else fail "main is pushed and no green warm-cache run built ${HEAD_SHA:0:7} — gh workflow run warm-cache --ref main, wait for it, run this again"; fi

  MARKET=$(gh api repos/jbrjake/claude-plugin-marketplace/contents/.claude-plugin/marketplace.json --jq .content 2>/dev/null | base64 -d 2>/dev/null \
    | python3 -c 'import json, sys
p = [p for p in json.load(sys.stdin)["plugins"] if p["name"] == "meshwork"]
s = p[0]["source"] if p else {}
print("ok" if s.get("source") == "github" and s.get("repo") == sys.argv[1] and not (set(s) - {"source", "repo"}) else "not ok: %s" % json.dumps(s))' "$REPO" 2>&1)
  if [[ $MARKET == ok ]]; then pass "the marketplace lists meshwork from $REPO with no pinned ref, so an install takes the newest tag"
  else fail "the marketplace entry for meshwork — $MARKET"; fi
  note "open on $REPO: $(gh issue list -R "$REPO" --json number --jq length 2>/dev/null) issues, $(gh pr list -R "$REPO" --json number --jq length 2>/dev/null) pull requests"
fi

# ------------------------------------------------- §8 the full demo
section 8 "the full demo, three public repos, on this build"
if [[ $OFFLINE -eq 1 ]]; then skip "scripts/demo-full.sh (offline)"
elif MESHWORK_BIN=$NEW ./scripts/demo-full.sh >"$S/demo.out" 2>&1; then pass "scripts/demo-full.sh plays through with MESHWORK_BIN at this build"
else fail "scripts/demo-full.sh:"; tail -8 "$S/demo.out" | cut -c1-140 | sed 's/^/        /'; fi

# ------------------------------------------------- §9 the gate
# PERF_STRICT=1: on a loaded machine the gate passes a wall-clock budget it could
# not judge, and before a release that is a failure. The pass wants a machine that
# can deliver the budgets.
section 9 "the gate"
if [[ $GATE -eq 0 ]]; then skip "./verify_meshwork.sh (--no-gate; cut-release.sh runs it before it tags)"
elif PERF_STRICT=1 ./verify_meshwork.sh >"$S/gate.out" 2>&1; then pass "$(tail -1 "$S/gate.out")"
else fail "./verify_meshwork.sh:"; grep -E 'FAIL|FAILED' "$S/gate.out" | head -8 | cut -c1-140 | sed 's/^/        /'; fi

# ------------------------------------------------- the reader's checks
cat <<EOF

== the reader's checks — no machine makes these; a session reads, the director rules
   1. $NOTES, whole: user impact first, plain English, nothing only this
      repo's sessions would know. Every fenced transcript in it is re-run on this
      build and copied from the run, never typed.
   2. README.md against the notes: each change the notes lead with that alters what a
      user types or reads has its place in the README, in the README's own words, and
      the counts the README states (tables, views, platforms) still hold.
   3. The skill's adoption and migration pages (install.md, adopt.md, migrate.md under
      .claude/skills/meshwork/references/) against hooks/session-start.sh and init as
      they are now: every step still true, every tell of a legacy deploy still real.
   4. git log $LAST..HEAD --oneline -- src hooks .claude FORMAT.md: every change a user
      or an adopter's session can see is in the notes; nothing in the notes is undone.
   5. The queue: $QUEUE.
      A release waits for an empty queue, or for the director's word on what waits.
   6. The cut is the director's word, in the transcript; then scripts/cut-release.sh $NEXT.
EOF
printf '\n'
if [[ $FAILURES -eq 0 ]]; then
  echo "preflight: every machine check passes ($SKIPS skipped) — the reader's checks above remain"
  exit 0
else
  echo "preflight: $FAILURES check(s) FAILED ($SKIPS skipped)"
  exit 1
fi
