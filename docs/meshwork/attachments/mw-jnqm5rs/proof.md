# The runner route, played against a dev box on halo

Played on 2026-12-23 (the stamps are UTC) with the binary built at 058d734, in a scratch clone
holding a crate with no dependencies and three tests: `two_is_two`, `only_on_linux` and
`only_on_macos`, the last two compiled only on their platform. The box is `november`, a 16 GiB
dev box opened by homelab's `docs/using.md`. The runner command is `box-runner.sh`, attached
beside this file: `describe` reads the box's `os-release`, and `run` ships the tree by rsync
and runs the argv over ssh. Each command is shown with its whole output, but for `lab box ls`,
where the other boxes' rows and the node's memory line are left out.

## The box

```console
$ lab box ls
BOX       SIZE    STATE  OWNER      SSH
november  16 GiB  up     meshwork   ubuntu@november
$ box-runner.sh november describe
ubuntu-x86_64-24.04
[exit 0]
```

## The clone names its runner

```console
$ cat docs/meshwork/.cache/runners.toml
[[runner]]
name = "november"
platform = "ubuntu"
arch = "x86_64"
version = "24.04"
command = ["/private/tmp/claude-501/s/602110762991/scratchpad/box-runner.sh", "november"]
timeout = 600
[exit 0]
```

## A run that asks for Linux closes on the box

```console
$ meshwork close ca-h00pc43
ca-h00pc43 open→done (verify exit 0)
ran on november (ubuntu-x86_64-24.04)
this session: 1 filed, 1 closed
[exit 0]
$ grep "→done" <the task file of ca-h00pc43>
- 2026-12-24T00:09Z open→done — verify exit 0 @ b48b4b5+1 on november (ubuntu-x86_64-24.04)
```

## A run that asks for macOS runs here

```console
$ meshwork close ca-jbbfg5d
note: ca-jbbfg5d closes against an uncommitted tree — this close checked nothing but its verify on: Cargo.lock
ca-jbbfg5d open→done (verify exit 0)
this session: 2 filed, 2 closed
[exit 0]
$ grep "→done" <the task file of ca-jbbfg5d>
- 2026-12-24T00:09Z open→done — verify exit 0 @ b48b4b5+3
```

## One of each: a pass from both

```console
$ meshwork close ca-svdv429
note: ca-svdv429 closes against an uncommitted tree — this close checked nothing but its verify on: Cargo.lock
ca-svdv429 open→done (verify exit 0)
ran on here (macos-aarch64-27.2.1), november (ubuntu-x86_64-24.04)
this session: 3 filed, 3 closed
[exit 0]
$ grep "→done" <the task file of ca-svdv429>
- 2026-12-24T00:09Z open→done — verify exit 0 @ b48b4b5+4 on here (macos-aarch64-27.2.1), november (ubuntu-x86_64-24.04)
```

## The clone cannot say Linux work passed on the Mac

```console
$ MESHWORK_RUNNER=here meshwork close ca-1zg09ex
meshwork: ca-1zg09ex stays open: verify failed — run on=linux cargo test only_on_linux: MESHWORK_RUNNER=here is macos-aarch64-27.2.1, which does not satisfy on=linux — this clone has november (ubuntu-x86_64-24.04), here (macos-aarch64-27.2.1) — nothing was run
[exit 1]
```

## The record's version wrong: refused, naming both

```console
$ meshwork close ca-1zg09ex
meshwork: ca-1zg09ex stays open: verify failed — run on=linux cargo test only_on_linux: november describes itself as ubuntu-x86_64-24.04, and this clone's record says ubuntu-x86_64-22.04 — nothing was run; correct docs/meshwork/.cache/runners.toml if the box has changed
[exit 1]
```

## The box down: the close fails, and nothing is built here

```console
$ lab box down november
november: scaled to zero; its home stays
$ lab box ls
BOX       SIZE    STATE  OWNER      SSH
november  16 GiB  down   meshwork   ubuntu@november
$ meshwork close ca-3qhrrm9
meshwork: ca-3qhrrm9 stays open: verify failed — run cargo test two_is_two: november did not describe itself: exit status: 255; output tail: ssh: connect to host november port 22: Connection refused — nothing was run, and no other runner is tried
[exit 1]
$ MESHWORK_RUNNER=here meshwork verify ca-3qhrrm9    # the same run passes here when asked to
ca-3qhrrm9 verify exit 0 (dry run — nothing closed)
[exit 0]
```
