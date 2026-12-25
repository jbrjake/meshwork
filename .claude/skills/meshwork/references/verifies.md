# Verify shapes beyond `run cargo test`

Read this when the task is an umbrella, a director-gated hold, a deliverable
file, when a `contains` pattern has to span lines, when a pass must come
from one platform, or when a close is refused or asks for approval. The
grammar itself is in SKILL.md.

## The one rule

A verify FAILS while the work is undone and passes only once it is done.
`start` red-checks it: "already green" means the verify cannot see the work,
so fix the verify before the work. `verify <id>` runs it any time and closes
nothing.

## Shapes

- **Umbrella** (a parent whose children are the work): `children done`. It
  holds when no task naming this one as `parent:` is live, and asks for no
  approval. A task with no children yet is refused, never passed, and a
  refused close lists the children still live: id, status, title. A task
  file that does not parse holds it too, by name, until `lint` is clean of
  it: its parent cannot be read. It sits
  inside `all(…)` beside a file check when the umbrella has a deliverable
  of its own.
- **Director-gated hold** (a ruling or a pick only the director makes): not a
  verify. Ask in the session; a question they cannot take now is
  `block <id> --director "<question>"`, which `prime` puts to them until
  `reopen <id> --answer "<their words>"` records the reply. An act
  only the director can do (a release, an install, a publish, an approval)
  is held the same way: `block <id> --director "<what is asked of them>"`,
  and when they say it is done, `reopen <id> --answer "<their words>"`.
  Where their answer or their act is the whole work (a read-back of what
  is already built, a sign-off), the verify waits on the line `reopen
  --answer` writes:
  `contains <task-file> /^- 20[0-9]{2}-.* director answered$/`. You never
  write that line by hand, and `--answer` takes only words they said in
  this session.
- **Deliverable file** (a doc, a script, a fixture): `exists <path>`, and
  `all(exists <path>, contains <path> <marker>)` when an empty stub must not
  pass. The `exists` arm tells lint the file is the work, so
  `verify-path-missing` stays quiet until it appears.
- **Text that must go away**: `lacks <path> <literal|/regex/>`. A missing
  file refuses rather than passes.
- **Scoped test run**: `run cargo test package=<crate> target=<name>
  <filter>` spells `-p` and `--test` without a leading dash in the verify.
- **Tests in a second workspace** (a `Cargo.toml` the repo's root does not
  reach): `run cargo test manifest=crates/engine/Cargo.toml <filter>`
  spells `--manifest-path`. The path is repo-relative and ends in
  `Cargo.toml`; `build` and `fmt` take it too. A verify that was shell
  only for `--manifest-path` is recast this way. A crate under
  `docs/meshwork/` is refused: the store carries tasks, and a task never
  builds what came with it.
- **A pass from one platform** (work that only one kind of machine can
  prove): `run on=<platform>[-<arch>[-<range>]] cargo test <filter>`, the
  token between `run` and the tool. The platform is `macos`, `windows`,
  `linux` (every distribution, and it takes no range) or a distribution's
  id (`ubuntu`). The arch is `aarch64`, `x86_64` or `any`. A range is `N`
  (that version and its point releases), `N+` or `N..M`, and follows an
  arch: `on=macos`, `on=linux-aarch64`, `on=ubuntu-x86_64-24.04+`,
  `on=ubuntu-any-24`. A machine the token does not describe never runs it,
  and which machine does is the clone's to say (`runners.md`).
  `all(…)` over two `run`s asks for a pass from each. Leave it off unless
  the platform is the point: a `run` with no `on=` passes anywhere.

## Regexes

`contains <path> /<regex>/` is grep-like: `^` and `$` anchor lines and `.`
stops at a newline, so a two-phrase `.*` pattern misses a marker that
wrapped. Prefer a one-line marker; a pattern that must span a wrap leads
with `(?s)`. A pattern that does not compile is refused where it is
written, with the reason.

Inside `all(…)` a pattern keeps its own commas:
`all(exists out.csv, contains out.csv /^1048576,[0-9]+/)`. It ends at the
`/` that a comma or the closing paren follows, so a slash that sits before
a comma inside the pattern is written `\/`.

## Approval

- `exists`, `absent`, `contains` and `lacks` only read. They run with no
  approval, at `start`, `verify` and `close`.
- `run cargo test` runs approval-free while the task's git history is
  store-only, so commit task files apart from code. Otherwise `close`
  refuses and names what to review; `close <id> --approve` shows the text
  and records this clone's approval.
- Legacy shell always sits behind that approval.

## Traps

- A grep that the task's own file, or an archived task, already satisfies
  is green before the work; point it at the artifact, not the store.
- Legacy shell verifies: a piped chain reports the tail's exit, and close's
  `sh -c` has no agent-shell functions such as `rg`. Recast to the DSL.
- `run cargo test` must observe `ok. N passed` with N ≥ 1; a filter that
  matches nothing is a failure, not a pass.
