"""Shared helpers for scripts/rubric — read-only over session transcripts and the stores.

Nothing here names a project. Task-id prefixes come from the `alias` in each sibling checkout's
`docs/meshwork/config.toml`. Transcripts are the standard `~/.claude/projects` (CLAUDE_PROJECTS
overrides it, for fixtures); no archive is assumed, and a user may not grant even that. Outputs
carry session and task ids, so they go to a path outside this repository.
"""
import json
import os
import re
import subprocess
import sys
from collections import defaultdict
from datetime import datetime

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.dirname(os.path.dirname(HERE))
CODE_ROOT = os.path.dirname(REPO)
PROJECTS = os.path.expanduser(os.environ.get("CLAUDE_PROJECTS", "~/.claude/projects"))
BIN = os.environ.get("MESHWORK_BIN") or os.path.join(REPO, "target", "release", "meshwork")


def aliases():
    out = set()
    for name in sorted(os.listdir(CODE_ROOT)):
        cfg = os.path.join(CODE_ROOT, name, "docs", "meshwork", "config.toml")
        if os.path.exists(cfg):
            m = re.search(r'^\s*alias\s*=\s*"([a-z]{2,3})"', open(cfg, encoding="utf-8").read(), re.M)
            if m:
                out.add(m.group(1))
    if not out:
        sys.exit(f"no sibling store with an alias under {CODE_ROOT}")
    return sorted(out)


ID = r"(?:%s)-[0-9a-z]{4,7}" % "|".join(aliases())


def out_path(p):
    full = os.path.realpath(p)
    if full == REPO or full.startswith(REPO + os.sep):
        sys.exit(f"refusing {p}: outputs carry session and task ids and live outside the repository")
    return full


def ts(s):
    try:
        return datetime.fromisoformat(s.replace("Z", "+00:00"))
    except (AttributeError, ValueError):
        return None


def text_of(content):
    if isinstance(content, str):
        return content
    if isinstance(content, list):
        return "\n".join(x.get("text", "") for x in content if isinstance(x, dict))
    return ""


def transcripts(root=None):
    """Main-chain session files, oldest first. Subagent transcripts are skipped, and so is the
    session running the script (CLAUDE_CODE_SESSION_ID): a session that studies transcripts
    quotes their transition lines, and they would be counted as its own."""
    root = root or PROJECTS
    me = os.environ.get("CLAUDE_CODE_SESSION_ID") or os.environ.get("CLAUDE_CODE_BRIDGE_SESSION_ID") or ""
    files = []
    for dirpath, _, names in os.walk(root):
        if "subagents" in dirpath.split(os.sep):
            continue
        files += [os.path.join(dirpath, n) for n in names if n.endswith(".jsonl") and not (me and n.startswith(me))]
    files.sort(key=os.path.getmtime)
    return files


def records(path, seen):
    """Main-chain records of one transcript, each record uuid once across files."""
    with open(path, encoding="utf-8", errors="replace") as f:
        for line in f:
            try:
                rec = json.loads(line)
            except ValueError:
                continue
            u = rec.get("uuid")
            if u:
                if u in seen:
                    continue
                seen.add(u)
            if rec.get("isSidechain"):
                continue
            yield rec


def portfolio_q(sql):
    """A pure read over every registered store (`portfolio q` never prunes sequence.md)."""
    out = subprocess.run([BIN, "portfolio", "q", "--json", sql], cwd=REPO, capture_output=True, text=True)
    if out.returncode != 0:
        sys.exit(f"portfolio q failed: {out.stderr.strip()[:300]}")
    d = json.loads(out.stdout)["data"]
    return [dict(zip(d["columns"], r)) for r in d["rows"]]


def links():
    """linked(a, b): an edge of any kind joins the two ids, either way, or they share a parent."""
    nbr, parent = defaultdict(dict), {}
    for r in portfolio_q("SELECT src_gid, dst_gid, kind FROM edges"):
        a, b = r["src_gid"].split("#", 1)[-1], r["dst_gid"].split("#", 1)[-1]
        nbr[a][b] = r["kind"]
        nbr[b][a] = r["kind"]
        if r["kind"] == "parent":
            parent[a] = b

    def kind_of(a, b):
        """The edge kind joining a and b, `sibling` for a shared parent, or None."""
        if b in nbr[a]:
            return nbr[a][b]
        if a in parent and parent.get(b) == parent[a]:
            return "sibling"
        return None

    def linked(a, b):
        return kind_of(a, b) is not None

    return linked, kind_of
