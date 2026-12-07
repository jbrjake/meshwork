#!/usr/bin/env python3
"""Replay the README's terminal transcripts against scratch stores.

Extracts fenced code blocks whose first line starts `$ `, executes each
command in document order against a scratch store in a tempdir, and
requires every pasted output line to appear in the real output, in order
(in-order subsequence: the README curates cargo noise out of its blocks,
so extra real lines are tolerated, missing or reordered pasted lines are
not). Ids are mapped pasted->minted as `add` commands run; timestamps and
git anchors are normalized on both sides. The first divergence is
reported by README line number. A line that is exactly `...` is an
elision marker, matched against nothing.

Three stores, mirroring the README's narratives:
- fence 1 (quick-start): repo `acme`, a cargo lib whose `stuff::thing`
  test is staged red and fixed at the `...` elision — `start` red-checks
  verifies, so green-at-start staging would add a warning line the
  pasted block doesn't show.
- fences 2+: repo `demo`, id alias set to `sa` before the first add
  (init derives `de` from the dir name); the tree is committed before
  each `prime`, whose pasted digest shows a clean store line. It holds
  the crate in `scripts/demo-engine`, the project `scripts/demo.sh` also
  runs on: `spill::cliff` is the repro whose run writes `repro.log`, and
  `spill::batch` is the fix's test, red until `config/engine.toml` sets
  the wakeup.
- `governor`, alias `go`, the sibling the README's ask is addressed to.
  A command that is exactly `cd ../<name>` switches the store every later
  command runs in, until the next such line. Both siblings are registered
  in a scratch portfolio, so the inbound side of an ask resolves.

The `meshwork` on PATH is the session shim (`hooks/meshwork`) over the
binary under test, in one session with a fixed id, so authored lines
(`handoff by …`) carry the author a session's verbs write. Each command runs under a `MESHWORK_TODAY` stamp one
minute after the last: `ready` orders by (seq, created) with no further
tiebreaker, so same-minute created stamps would leave tied rows to engine
luck — the README's row order encodes add order, and a distinct minute per
command pins exactly that. Ids mint from `MESHWORK_ID_SEED`, so they are
the same on every run: `lint` lists findings of one code in id order, and
with random ids two such lines in one fence would swap from run to run.
"""

import os
import re
import shutil
import subprocess
import sys
import tempfile
import uuid
from pathlib import Path

ENGINE = Path(__file__).resolve().parent / "demo-engine"
SHIM = Path(__file__).resolve().parent.parent / "hooks" / "meshwork"
ID_SEED = "1"
# The variables the shim reads a session id from, and the one session the
# README's world runs in: a fixed id, derived and never typed, so every
# authored line is the same on every run.
SESSION_ID_VARS = ("CLAUDE_CODE_SESSION_ID", "CLAUDE_CODE_BRIDGE_SESSION_ID")
SESSION_ID = str(uuid.uuid5(uuid.NAMESPACE_DNS, "readme.meshwork"))

MINTED_ID = re.compile(r"\b[a-z]{2}-[a-z0-9]{7}\b")
HEREDOC = re.compile(r"<<-?\s*'?(\w+)'?")
NORM = [
    (re.compile(r"\d{4}-\d{2}-\d{2}T\d{2}:\d{2}Z"), "<TS>"),
    (re.compile(r"@ [0-9a-f]{4,40}(\+[1-9][0-9]*)?"), "@ <HASH>"),
]

RED_LIB = """#[cfg(test)]
mod stuff {
    #[test]
    fn thing() {
        assert!(false, "the work is not done yet");
    }
}
"""
GREEN_LIB = """#[cfg(test)]
mod stuff {
    #[test]
    fn thing() {}
}
"""


def normalize(line):
    line = line.rstrip()
    for rx, sub in NORM:
        line = rx.sub(sub, line)
    return line


class Segment:
    def __init__(self, lineno, script, expected):
        self.lineno = lineno  # README line of the `$ ` command
        self.script = script  # command incl. any heredoc body
        self.expected = expected  # [(lineno, text)] pasted output


def is_transcript(fence):
    return fence[0][1].startswith("$ ")


def is_task_file(fence):
    """A pasted task file: a fence that opens on frontmatter with an id."""
    return len(fence) > 1 and fence[0][1] == "---" and fence[1][1].startswith("id: ")


def readme_fences(path):
    """The fenced blocks the replay holds, in document order: the
    transcripts (first content line starts `$ `) and the pasted task files."""
    fences, cur, in_fence = [], None, False
    for n, raw in enumerate(path.read_text().splitlines(), 1):
        if raw.lstrip().startswith("```"):
            if in_fence and cur:
                fences.append(cur)
            cur, in_fence = [], not in_fence
            continue
        if in_fence:
            cur.append((n, raw))
    return [f for f in fences if f and (is_transcript(f) or is_task_file(f))]


def check_task_file(fence, store, id_map, dump):
    """A pasted task file is the store's file for that id, whole, as it
    stands at this point of the document. Returns 0, or 1 after reporting
    the first line that differs."""
    pasted_id = fence[1][1][len("id: "):].strip()
    minted = id_map.get(pasted_id, pasted_id)
    root = store.path / "docs" / "meshwork"
    paths = [*root.glob(f"{minted}-*.md"), *root.glob(f"archive/{minted}-*.md")]
    if not paths:
        print(f"readme-transcripts: FAIL — README.md:{fence[0][0]} pastes {pasted_id}, which the store does not hold")
        return 1
    text = paths[0].read_text()
    if dump:
        dump.write(f"== {paths[0].name} at README.md:{fence[0][0]}\n{text}\n")
    actual = [normalize(l) for l in text.rstrip("\n").split("\n")]
    want = [(n, normalize(apply_map(id_map, t))) for n, t in fence]
    for i, (lineno, line) in enumerate(want):
        if i >= len(actual) or actual[i] != line:
            print(f"readme-transcripts: FAIL — README.md:{lineno} is not line {i + 1} of the task file")
            print(f"  pasted (normalized): {line}")
            print("  the file (normalized):")
            for real in actual:
                print(f"    {real}")
            return 1
    if len(actual) > len(want):
        print(f"readme-transcripts: FAIL — the task file pasted at README.md:{fence[0][0]} has {len(actual) - len(want)} more line(s)")
        for real in actual:
            print(f"    {real}")
        return 1
    return 0


def split_segments(fence):
    segs, i = [], 0
    while i < len(fence):
        lineno, text = fence[i]
        script = [text[2:]]
        i += 1
        heredoc = HEREDOC.search(script[0])
        if heredoc:
            while i < len(fence):
                script.append(fence[i][1])
                i += 1
                if script[-1].strip() == heredoc.group(1):
                    break
        expected = []
        while i < len(fence) and not fence[i][1].startswith("$ "):
            expected.append(fence[i])
            i += 1
        segs.append(Segment(lineno, "\n".join(script), expected))
    return segs


class Store:
    def __init__(self, path):
        self.path = path

    def pre_command(self, script):
        pass

    def on_elision(self):
        pass


class AcmeStore(Store):
    """Quick-start scratch: cargo lib, `stuff::thing` red until the elision."""

    def on_elision(self):
        (self.path / "src" / "lib.rs").write_text(GREEN_LIB)


class DemoStore(Store):
    """Workflow scratch: commit before `prime` — its pasted store line is clean."""

    def pre_command(self, script):
        if script.startswith("meshwork prime"):
            git(self.path, "add", "-A")
            git(self.path, "commit", "-q", "-m", "stage")


def git(cwd, *args):
    subprocess.run(
        ["git", *args], cwd=cwd, check=True,
        stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True,
    )


def init_scratch_repo(tmp, name):
    repo = tmp / name
    repo.mkdir()
    git(tmp, "init", "-q", name)
    git(repo, "config", "user.name", "Replay")
    git(repo, "config", "user.email", "replay@example.invalid")
    git(repo, "config", "commit.gpgsign", "false")
    return repo


def stage_acme(tmp):
    repo = init_scratch_repo(tmp, "acme")
    (repo / "Cargo.toml").write_text(
        '[package]\nname = "acme"\nversion = "0.1.0"\nedition = "2021"\n'
    )
    (repo / "src").mkdir()
    (repo / "src" / "lib.rs").write_text(RED_LIB)
    (repo / ".gitignore").write_text("/target\n")
    git(repo, "add", "-A")
    git(repo, "commit", "-q", "-m", "scaffold")
    return AcmeStore(repo)


def stage_store(tmp, env, name, alias, project=None):
    """A workflow scratch: `project`'s files if it has one, `meshwork init`,
    the id alias pinned, committed."""
    repo = init_scratch_repo(tmp, name)
    if project:
        shutil.copytree(
            project, repo, dirs_exist_ok=True,
            ignore=shutil.ignore_patterns("target", "Cargo.lock"),
        )
    subprocess.run(
        [os.environ["MESHWORK_BIN"], "init"], cwd=repo, env=env, check=True,
        stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True,
    )
    config = repo / "docs" / "meshwork" / "config.toml"
    text = config.read_text()
    minted = f'alias = "{name[:2]}"'
    assert minted in text, f"init minted an unexpected alias:\n{text}"
    config.write_text(text.replace(minted, f'alias = "{alias}"'))
    git(repo, "add", "-A")
    git(repo, "commit", "-q", "-m", "scaffold")
    return DemoStore(repo)


SIBLINGS = {"demo": "sa", "governor": "go"}
PROJECTS = {"demo": ENGINE}
CD_SIBLING = re.compile(r"cd \.\./(\w+)")


def stage_portfolio(tmp):
    """A registry naming every sibling, checkouts pointed into the tempdir."""
    portfolio = tmp / "portfolio"
    portfolio.mkdir()
    (portfolio / "repos.toml").write_text("".join(
        f'[[repo]]\nname = "{name}"\nremote = "git@github.com:example/{name}.git"\n\n'
        for name in SIBLINGS
    ))
    (portfolio / "repos.local.toml").write_text("[paths]\n" + "".join(
        f'{name} = "{tmp / name}"\n' for name in SIBLINGS
    ))
    return portfolio


def minute_clock(start="2026-08-06T21:00Z"):
    """Minting stamps one minute apart, so tied-seq rows sort by add order."""
    day, hhmm = start.split("T")
    base = int(hhmm[:2]) * 60 + int(hhmm[3:5])
    n = 0
    while True:
        h, m = divmod(base + n, 60)
        yield f"{day}T{h % 24:02}:{m:02}Z"
        n += 1


def build_env(tmp):
    env = {k: v for k, v in os.environ.items() if not k.startswith("MESHWORK_")}
    env.pop("CARGO_TARGET_DIR", None)  # the scratch crates build inside the tempdir
    bindir = tmp / "bin"
    bindir.mkdir()
    shim = bindir / "meshwork"
    shim.write_text(session_shim(os.environ["MESHWORK_BIN"]))
    shim.chmod(0o755)
    env["PATH"] = f"{bindir}:{env.get('PATH', '')}"
    env["MESHWORK_PORTFOLIO"] = str(stage_portfolio(tmp))
    for name in SESSION_ID_VARS:
        env.pop(name, None)
    env[SESSION_ID_VARS[0]] = SESSION_ID
    env["MESHWORK_ID_SEED"] = ID_SEED
    return env


def session_shim(binary):
    """The canonical shim with its last line pointed at the binary under test.

    The author every authored line carries is the shim's to supply, so the
    replay runs the shim's own lines: what it does with a session id is
    what the README shows, and a change to it changes the replay.
    """
    lines = SHIM.read_text().splitlines()
    assert lines[-1].startswith("exec "), f"{SHIM} no longer ends on its exec line"
    assert all(v in "\n".join(lines) for v in SESSION_ID_VARS), f"{SHIM} reads other variables"
    return "\n".join([*lines[:-1], f'exec "{binary}" "$@"']) + "\n"


def grow_id_map(id_map, expected, actual_text):
    """Pair pasted ids with minted ids, in order of first appearance."""
    def fresh(text, known):
        out = []
        for m in MINTED_ID.findall(text):
            if m not in known and m not in out:
                out.append(m)
        return out

    pasted = fresh("\n".join(t for _, t in expected), id_map)
    minted = fresh(actual_text, set(id_map.values()))
    id_map.update(zip(pasted, minted))


def apply_map(id_map, text):
    for pasted, minted in id_map.items():
        text = text.replace(pasted, minted)
    return text


def fail(seg, fence_line, divergent, actual_lines):
    lineno, text = divergent
    print(f"readme-transcripts: FAIL — README.md:{lineno} diverges from the real run")
    print(f"  block starts at README.md:{fence_line}")
    print(f"  command (README.md:{seg.lineno}): $ {seg.script.splitlines()[0]}")
    print(f"  pasted line never appeared (normalized): {text}")
    print("  real output (normalized):")
    for line in actual_lines:
        print(f"    {line}")
    return 1


def main():
    readme = Path(sys.argv[1] if len(sys.argv) > 1 else "README.md")
    blocks = readme_fences(readme)
    fences = [f for f in blocks if is_transcript(f)]
    if not fences:
        print(f"readme-transcripts: FAIL — no `$ ` transcript fences in {readme}")
        return 1
    if "meshwork init" not in fences[0][0][1]:
        print("readme-transcripts: FAIL — first transcript fence is not the quick-start")
        return 1

    with tempfile.TemporaryDirectory() as tmpdir:
        tmp = Path(tmpdir)
        env = build_env(tmp)
        acme = stage_acme(tmp)
        siblings = {
            name: stage_store(tmp, env, name, alias, PROJECTS.get(name))
            for name, alias in SIBLINGS.items()
        }
        sibling = siblings["demo"]
        id_map, ncmds, clock = {}, 0, minute_clock()
        # README_REPLAY_DUMP=<file>: every command with its whole real
        # output, the source a pasted line is copied from.
        dump = open(os.environ["README_REPLAY_DUMP"], "w") if os.environ.get("README_REPLAY_DUMP") else None

        idx = -1
        for fence in blocks:
            if is_task_file(fence):
                if check_task_file(fence, sibling, id_map, dump):
                    return 1
                continue
            idx += 1
            for seg in split_segments(fence):
                script = apply_map(id_map, seg.script)
                if idx > 0 and (cd := CD_SIBLING.fullmatch(script.strip())):
                    sibling = siblings[cd.group(1)]
                store = acme if idx == 0 else sibling
                # The README models a session: the shim names the author,
                # with its session id, and no command names one by hand.
                if re.search(r"(^|\s)--as(\s|=)", script) or "MESHWORK_AUTHOR=" in script:
                    print(f"readme-transcripts: FAIL — README.md:{seg.lineno} names an author by hand")
                    print("  the session shim supplies it, with the session id: drop the flag")
                    return 1
                store.pre_command(script)
                env["MESHWORK_TODAY"] = next(clock)
                proc = subprocess.run(
                    ["bash", "-c", script], cwd=store.path, env=env,
                    stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                    text=True, timeout=300,
                )
                ncmds += 1
                if dump:
                    dump.write(f"$ {script}\n{proc.stdout}\n")
                if re.search(r"\bmeshwork add\b", script):
                    grow_id_map(id_map, seg.expected, proc.stdout)
                actual = [normalize(l) for l in proc.stdout.splitlines() if l.strip()]
                cursor = 0
                for lineno, text in seg.expected:
                    if not text.strip():
                        continue
                    if text.strip() == "...":
                        store.on_elision()
                        continue
                    want = normalize(apply_map(id_map, text))
                    while cursor < len(actual) and actual[cursor] != want:
                        cursor += 1
                    if cursor == len(actual):
                        return fail(seg, fence[0][0], (lineno, text), actual)
                    cursor += 1

    files = len(blocks) - len(fences)
    print(f"readme-transcripts: OK — {len(fences)} fences, {ncmds} commands replayed clean, {files} task file(s) as pasted")
    return 0


if __name__ == "__main__":
    sys.exit(main())
