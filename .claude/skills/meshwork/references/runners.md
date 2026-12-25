# Runners: where a `run` executes

Read this before you name a runner for this clone or write the command one
is reached by, and when a close says no runner satisfies a `run`.

## What a runner is

A runner is a place a `run` executes. The machine you are on is one, named
`here`: the binary describes it (`macos-aarch64-27.2`) and tries it last.
A clone names its other runners in `docs/meshwork/.cache/runners.toml`.
That file is gitignored and is never committed: where this clone's tree
is sent is this clone's choice, and one that git tracks is refused, with
every `run`, until `git rm` removes it. A task names a platform (`on=`,
in `verifies.md`) and never a machine.

```toml
[[runner]]
name = "sierra"
platform = "ubuntu"
arch = "x86_64"
version = "24.04"
command = ["../homelab/scripts/lab", "box", "verify", "sierra"]
timeout = 900
```

- `name`: letters, digits, `_ . -`. `here` is taken.
- `platform`, `arch`, `version`: what the runner is. `macos`, `windows` or
  a distribution's id; `aarch64` or `x86_64`; dotted numbers.
- `command`: an argv array. A relative program is read from the repo root.
- `timeout`: whole seconds for one `run`. Without it, five minutes.

A key the format does not have, a missing one or a name used twice refuses
every `run` until the file is mended. No runner is skipped.

## Which runner a `run` goes to

The first, in the file's order, whose description satisfies the `run`'s
`on=` and that is up; `here` comes last. A `run` with no `on=` is
satisfied by every runner, so it goes to the first one listed that is up.
`MESHWORK_RUNNER=<name>` narrows the choice to one runner, which must
still satisfy: `MESHWORK_RUNNER=here meshwork verify <id>` runs it on the
machine.

A runner that is down is passed over for the next that satisfies, with a
`note:` that names both as it happens. Down means its command could not
be started or did not answer `describe`. So with every box down, a `run`
with no `on=` ends on the machine: a `run` that must never build there
says `on=`.

`start` red-checks through the same route. When nothing ran, it says
`red-check ran nothing for <id>` and why, and starts the task: the verify
has not been seen red, so run `verify <id>` once a runner is up.

When no runner satisfies, the close is refused with nothing run, and the
refusal names the `on=` and every runner the clone has. When none that
satisfies is up, the verify fails and names each. Once a `run` has started
on a runner its verdict is final: a failure or a timeout there is not
tried on another. A pass with a `run` off the machine says where, `ran on
sierra (ubuntu-x86_64-24.04)`, and the same words end the task's done
line.

Legacy shell is never sent to a runner. Recast it to `run` first.

## What a runner command does

The binary appends one of two things to `command` and starts it from the
repo root:

- `describe`: print the runner's description on one line of stdout,
  `<platform>-<arch>-<version>`, such as `ubuntu-x86_64-24.04`. It is
  asked before every run and must be what the file records, or the run is
  refused, naming both.
- `run <argv…>`: bring this checkout's tree, as it stands, to the runner;
  run the argv from the tree's root there; print its output and exit with
  its status. The argv arrives one element each (`cargo`, `test`,
  `--package=demo`, `spill::`). A pass is judged as it is on the machine:
  exit 0, and for `cargo test` an `ok. N passed` with N of 1 or more.

The command starts with `PATH`, `HOME`, `CARGO_HOME` and `TMPDIR` and no
other variable. There is no `SSH_AUTH_SOCK`, so an ssh command names its
key (`-i`, or `IdentityFile` in `~/.ssh/config`). ssh hands its arguments
to the remote shell as one string, so quote each element of the argv. The
binary opens no connection and ships nothing itself: the command does.

The run is over when the command exits. A process it leaves behind, such
as an ssh master kept for the next call, is not waited on, so print the
output before exiting. A run that passes its `timeout` is killed with
every process the command started on this machine, and so is one the
session interrupts; what it started on the box is the command's to end
(`ssh -tt`, or a `timeout` on the far side). The command has no terminal
and cannot prompt.
