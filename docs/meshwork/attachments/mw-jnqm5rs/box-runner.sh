#!/bin/sh
# A runner command for one dev box, written from meshwork's
# references/runners.md for the proof of the route. In runners.toml:
#   command = ["<this file>", "<box>"]
# meshwork appends `describe` or `run <argv…>` and starts it from the
# repo root with PATH, HOME, CARGO_HOME and TMPDIR and nothing else.
set -eu
box=$1
shift
# No agent is reachable under that environment: the key is named here.
ssh_box() {
  ssh -o BatchMode=yes -o ConnectTimeout=10 -i "$HOME/.ssh/id_ed25519" "ubuntu@$box" "$@"
}
case $1 in
describe)
  # One line on stdout: <platform>-<arch>-<version>.
  ssh_box '. /etc/os-release && printf "%s-%s-%s\n" "$ID" "$(uname -m)" "$VERSION_ID"'
  ;;
run)
  shift
  tree="verify/$(basename "$PWD")"
  ssh_box "mkdir -p '$tree'"
  # This checkout's tree as it stands; the box holds no git credential.
  rsync -a --delete --exclude target --exclude .git \
    -e "ssh -o BatchMode=yes -o ConnectTimeout=10 -i $HOME/.ssh/id_ed25519" \
    ./ "ubuntu@$box:$tree/"
  # ssh hands the remote shell one string, so each element is quoted.
  quoted=""
  for word in "$@"; do
    quoted="$quoted '$(printf '%s' "$word" | sed "s/'/'\\\\''/g")'"
  done
  ssh_box "cd '$tree' && exec $quoted"
  ;;
*)
  echo "box-runner: unknown word: $1" >&2
  exit 2
  ;;
esac
