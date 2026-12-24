---
id: mw-jnqm5rs
title: Prove the runner route on a dev box on halo
status: done
category: core/verify
needs: [mw-6s5neqs]
parent: mw-9t3t1d0
verify: "all(exists docs/meshwork/attachments/mw-jnqm5rs/proof.md, contains docs/meshwork/attachments/mw-jnqm5rs/proof.md /\\(ubuntu-x86_64-24\\.04\\)$/, contains docs/meshwork/attachments/mw-jnqm5rs/proof.md /16 GiB/)"
docs:
  - homelab#docs/using.md#a-place-to-work-a-dev-box
seq: 29
created: 2026-12-23T22:07Z
attachments: [attachments/mw-jnqm5rs/proof.md, attachments/mw-jnqm5rs/box-runner.sh]
---

The director, 2026-12-23, in session: "you can set up a homelab agent instance on the halo to test,
the homelab project has docs for you to follow". On its size he first said "make sure your agent
instance is only 8 gb", and, told that a dev box is 16, 32 or 64 GiB: "oh yeah sorry use 16".

**What.** The route of mw-6s5neqs, played against a real box and recorded. A dev box on halo, opened
by homelab's `docs/using.md` ("Open a new one": `LAB_OWNER=meshwork lab box new <name>`, commit the
one file alone, push), named by homelab's `docs/names.md` (the next active after `victor` is
`november`), at 16 GiB. `.cache/runners.toml` in a scratch clone names it, with a command that
ships the tree by rsync and runs the argv over ssh. Then, in that scratch store:

- a `run` with `on=ubuntu-x86_64` closes, and its log line ends `on <name> (ubuntu-x86_64-24.04)`;
- a `run` with `on=macos` beside it runs here;
- with the box down (`lab box down <name>`), the close fails and nothing is built here;
- with the record's version wrong, the close is refused, naming both descriptions.

The record is `proof.md` under this task's attachments: each command and its whole output, and
`lab box ls` showing the box's size. Stop the box when the record is written.

**Not here.** homelab's own runner command (`lab box verify`), which is theirs to build against
the skill reference mw-6s5neqs lands.

## log
- 2026-12-23T22:07Z created
- 2026-12-24T00:08Z open→doing — claimed by claude (b4885666-3c64-4d05-a27d-d6addf556a86)
- 2026-12-24T00:11Z doing→done — verify exit 0 @ 9605460+7

## comments
- 2026-12-24T00:11Z [claude (b4885666-3c64-4d05-a27d-d6addf556a86)] Played on `november`, 16 GiB, with the binary built at 058d734. `proof.md` is the record and `box-runner.sh` the command it used; both are attached.
  
  What the box showed:
  
  - A test compiled only on Linux closed on the box, and its done line ends `on november (ubuntu-x86_64-24.04)`. A test compiled only on macOS closed here, and its done line is the one a close has always written. `all(…)` over the two took a pass from each: `on here (macos-aarch64-27.2.1), november (ubuntu-x86_64-24.04)`.
  - Linux work held to the Mac with `MESHWORK_RUNNER=here` was refused, with nothing run.
  - With the clone's record saying 22.04, the close was refused, naming both descriptions.
  - With the box down, a `run` that any machine could pass failed at `describe` with ssh's own words, and nothing was built here. The same run passed here once it was asked to, with `MESHWORK_RUNNER=here`.
  
  Two things learned about a runner command on this Mac:
  
  - ssh reached the box under the env scrub. The command names the key with `-i ~/.ssh/id_ed25519`, and no agent was needed. The snag the handoff expected did not happen here; a key that needs an agent would still hit it.
  - On the box, `cargo` is on the PATH of a non-interactive ssh (`/opt/cargo/bin`, 1.100.0), and `/etc/os-release` with `uname -m` spells the description as `on=` takes it.
  
  The record leaves out the other boxes' rows of `lab box ls` and the node's memory line: this repo is public, and they are homelab's.
  
  The box is stopped (`lab box down november`). Its file is still in homelab, pushed as `16f2a8c box: november`, so it is listed as down and comes back with `lab box up november`. Removing it is deleting that file and pushing.
