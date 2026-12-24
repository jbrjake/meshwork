#!/usr/bin/env python3
"""One projects tree out of several transcript roots, by symlink. Read-only over the roots.

    python3 -I scripts/survey/union.py <out-dir> <root> [<root> …]

A transcript archive, the live `~/.claude/projects` and an unpacked older archive overlap: the
same session sits in two of them, and the live copy is the longer one while the session is still
running. For each `<root>/<slug>/<session>.jsonl` the largest copy wins; `<out-dir>/<slug>/` gets
a symlink to it and one to the session's own directory beside it (its subagent transcripts).
Point `CLAUDE_PROJECTS` at `<out-dir>`. The out directory must sit outside the repository.
"""
import glob
import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import common as c  # noqa: E402


def main(argv):
    if len(argv) < 2:
        sys.exit(__doc__.strip().splitlines()[2].strip())
    out = os.path.realpath(os.path.expanduser(argv[0]))
    repo = os.path.realpath(c.REPO)
    if os.path.commonpath([out, repo]) == repo:
        sys.exit("the out directory must not be inside the repository")
    best = {}                                   # (slug, session file) -> (size, path)
    per_root = []
    for root in argv[1:]:
        root = os.path.realpath(os.path.expanduser(root))
        files = glob.glob(os.path.join(glob.escape(root), "*", "*.jsonl"))
        per_root.append((root, len(files)))
        for f in files:
            key = (os.path.basename(os.path.dirname(f)), os.path.basename(f))
            size = os.path.getsize(f)
            if key not in best or size > best[key][0]:
                best[key] = (size, f)
    for (slug, name), (_, src) in best.items():
        d = os.path.join(out, slug)
        os.makedirs(d, exist_ok=True)
        for s, link in ((src, os.path.join(d, name)), (src[:-len(".jsonl")], os.path.join(d, name[:-len(".jsonl")]))):
            if os.path.lexists(link):
                os.remove(link)
            if os.path.exists(s):
                os.symlink(s, link)
    for root, n in per_root:
        won = sum(1 for _, src in best.values() if src.startswith(root + os.sep))
        print(f"{n:6d} sessions, {won:6d} taken  {root}")
    print(f"{len(best):6d} sessions in {out}")


if __name__ == "__main__":
    main(sys.argv[1:])
