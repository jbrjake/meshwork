#!/usr/bin/env python3
"""Four probes of a built binary, in a scratch directory outside this repository.

    python3 -I scripts/pins/probe.py <meshwork binary> <scratch directory>

1. link     Does a `docs:` link resolve when its fragment is a clause id (`#sp-…`), a heading slug,
            the `§-` short form, a sub-heading?
2. key      What does the binary make of a task carrying a key it does not know (`cites:`)?
3. map      What does it make of a `docs:` item written as a `{ref, sha}` map?
4. cost     What does resolving a pin cost? `q` is timed on a copy of the store with the most pins,
            its pinned documents present and then removed (each resolve then fails at the read).

Every process gets its cwd and environment explicitly; no MESHWORK_* variable reaches it. The copy
in 4 holds another store's task files, which is why the scratch directory may not sit in here.
"""
import os
import pathlib
import shutil
import statistics
import subprocess
import sys
import time

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import common as c  # noqa: E402

SPEC = ("# Spec\n\n## Spill batches {#sp-spill-batch}\n\nBatches flush at 64 rows.\n\n"
        "### Detail\n\nsub.\n\n## Other\n\nplain.\n")
ENV = {k: v for k, v in os.environ.items() if not k.startswith("MESHWORK_")} | {"MESHWORK_AUTHOR": "probe"}


def run(binary, cwd, *args):
    return subprocess.run([binary, *args], cwd=cwd, env=ENV, capture_output=True, text=True)


def fresh(scratch, name):
    d = scratch / name
    shutil.rmtree(d, ignore_errors=True)
    d.mkdir(parents=True)
    subprocess.run(["git", "init", "-q"], cwd=d, check=True)
    top = subprocess.run(["git", "rev-parse", "--show-toplevel"], cwd=d, capture_output=True, text=True)
    assert pathlib.Path(top.stdout.strip()).resolve() == d.resolve(), "scratch store is not its own git root"
    return d


def said(p, *needles):
    return [l.strip() for l in (p.stdout + p.stderr).splitlines() if any(n in l for n in needles)]


def probe_store(binary, scratch):
    d = fresh(scratch, "pins-probe")
    assert run(binary, d, "init").returncode == 0
    (d / "docs" / "SPEC.md").write_text(SPEC)
    ids = {}
    print("1. link")
    for frag in ("sp-spill-batch", "spill-batches-sp-spill-batch", "§-spill-batches", "detail"):
        p = run(binary, d, "add", f"link {frag}", "--docs", f"docs/SPEC.md#{frag}", "--verify", "absent done.txt")
        ids[frag] = p.stdout.split()[0]
        print(f"   docs/SPEC.md#{frag}: add exit {p.returncode}; {said(p, 'anchor') or 'resolves'}")
    files = {frag: next((d / "docs" / "meshwork").glob(f"{tid}-*.md")) for frag, tid in ids.items()}

    print("2. key")
    f = files["detail"]
    f.write_text(f.read_text().replace("\nstatus:", "\ncites:\n  - ref: docs/SPEC.md#sp-spill-batch\n"
                                       "    sha: " + "ab" * 32 + "\nstatus:", 1))
    for verb in (["show", ids["detail"]], ["lint"]):
        p = run(binary, d, *verb)
        print(f"   {' '.join(verb[:1])}: exit {p.returncode}; {said(p, 'cites', 'unknown', 'INVALID') or 'says nothing of it'}")

    print("3. map")
    f = files["§-spill-batches"]
    f.write_text(f.read_text().replace("  - docs/SPEC.md#§-spill-batches",
                                       "  - ref: docs/SPEC.md#sp-spill-batch\n    sha: " + "ab" * 32, 1))
    for verb in (["show", ids["§-spill-batches"]], ["lint"]):
        p = run(binary, d, *verb)
        print(f"   {' '.join(verb[:1])}: exit {p.returncode}; {said(p, 'INVALID', 'parse')[:1]}")


def bench(binary, d, label, n=9):
    ms = []
    for _ in range(n):
        t = time.perf_counter()
        assert run(binary, d, "q", "SELECT count(*) FROM tasks").returncode == 0
        ms.append((time.perf_counter() - t) * 1000)
    print(f"   {label:34} median {statistics.median(ms):6.1f} ms  min {min(ms):6.1f}  max {max(ms):6.1f}  (n={n})")
    return statistics.median(ms)


def probe_cost(binary, scratch):
    print("4. cost")
    source = next((repo for repo, label in c.stores() if repo != c.REPO), None)
    refs = [r for fm, _ in c.documents(source / "docs" / "meshwork") for r in c.pins(fm)] if source else []
    if not refs:
        print("   no store beside this checkout carries a pin")
        return
    d = fresh(scratch, "pins-cost")
    shutil.copytree(source / "docs" / "meshwork", d / "docs" / "meshwork")
    docs = sorted({c.split_link(source, r.rsplit("#", 1)[0])[1] for r in refs
                   if c.split_link(source, r.rsplit("#", 1)[0])[0] == source})
    for path in docs:
        (d / path).parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(source / path, d / path)
    count = "SELECT count(*) AS pins, sum(CASE WHEN resolved THEN 1 ELSE 0 END) AS resolved FROM covers"
    print("   " + " ".join(run(binary, d, "q", count).stdout.split()))
    print(f"   pinned documents: {len(docs)}, sizes {[f'{(d / p).stat().st_size // 1024}KB' for p in docs]}")
    present = bench(binary, d, "q, pinned documents present")
    for path in docs:
        (d / path).unlink()
    print("   " + " ".join(run(binary, d, "q", count).stdout.split()))
    removed = bench(binary, d, "q, pinned documents removed")
    print(f"   difference {present - removed:.1f} ms over {len(refs)} pins: {(present - removed) / len(refs):.3f} ms a pin")


def main():
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    binary, scratch = str(pathlib.Path(sys.argv[1]).resolve()), pathlib.Path(sys.argv[2]).resolve()
    if scratch == c.REPO or c.REPO in scratch.parents:
        sys.exit("the scratch directory must sit outside this repository")
    scratch.mkdir(parents=True, exist_ok=True)
    probe_store(binary, scratch)
    probe_cost(binary, scratch)


if __name__ == "__main__":
    main()
