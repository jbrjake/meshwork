#!/usr/bin/env python3
"""Shared pieces of the pin surveys (scripts/pins/README.md). Not run directly.

Nothing here names a project. A store is a sibling directory of this checkout that carries
`docs/meshwork/`; each is printed as a letter, most pins first, and this checkout under its own
name. Everything is read-only.
"""
import os
import pathlib
import re
import string

HERE = pathlib.Path(__file__).resolve().parent
REPO = HERE.parent.parent
TOOL = REPO.name
CODE_ROOT = REPO.parent
PROJECTS = pathlib.Path(os.path.expanduser(os.environ.get("CLAUDE_PROJECTS", "~/.claude/projects")))

ANCHOR = re.compile(r"\{#(sp-[a-z0-9-]+)\}\s*$")
PIN_REF = re.compile(r"^\s+- ref:\s*\"?([^\s\"]+)", re.M)
LIVE = re.compile(r"^status: (open|doing|blocked)\s*$", re.M)
FENCE = re.compile(r"^\s*(?:(?:[-*+]|\d+[.)])\s+)?```")


def documents(store):
    """Every task document of a store, loose files and archive bundles alike."""
    for f in sorted(store.glob("*.md")) + sorted(store.glob("archive/*.md")):
        text = f.read_text(errors="replace")
        starts = [m.start() for m in re.finditer(r"^---\nid: ", text, re.M)]
        for i, s in enumerate(starts):
            doc = text[s : starts[i + 1] if i + 1 < len(starts) else len(text)]
            end = doc.find("\n---", 4)
            yield (doc[4:end], doc[end + 4 :]) if end > 0 else (doc, "")


def items(fm, key):
    """The entries of a frontmatter list, block or flow."""
    m = re.search(rf"^{key}:(.*)\n((?:[ \t]+.*\n?|\n)*)", fm + "\n", re.M)
    if not m:
        return []
    if m.group(1).strip().startswith("["):
        return [x.strip().strip("\"'") for x in m.group(1).strip().strip("[]").split(",") if x.strip()]
    return [l.strip()[2:].strip().strip("\"'") for l in m.group(2).splitlines() if l.strip().startswith("- ")]


def pins(fm):
    """The refs of a task's `covers:` entries."""
    m = re.search(r"^covers:.*\n((?:[ \t]+.*\n?)*)", fm + "\n", re.M)
    return PIN_REF.findall(m.group(0)) if m else []


def split_link(repo_dir, link):
    """A `docs:` link as (directory it resolves in, path, fragment or None)."""
    parts = link.split("#")
    base = repo_dir
    if len(parts) > 1 and "/" not in parts[0] and "." not in parts[0]:
        base, parts = CODE_ROOT / parts[0], parts[1:]
    return base, parts[0], (parts[1] if len(parts) > 1 else None)


def headings(text):
    """(level, text, clause id or None) for every heading outside fenced code."""
    out, fence = [], False
    for line in text.splitlines():
        if FENCE.match(line):
            fence = not fence
            continue
        m = None if fence else re.match(r"(#+) (.*)", line)
        if m:
            a = ANCHOR.search(m.group(2))
            out.append((len(m.group(1)), m.group(2).strip(), a.group(1) if a else None))
    return out


def slug(t):
    return re.sub(r"[^a-z0-9]+", "-", t.lower()).strip("-")


def github_slug(t):
    return "".join("-" if c == " " else c.lower() for c in t.strip() if c == " " or c.isalnum() or c in "-_").lstrip("-")


def find_heading(heads, frag):
    """The index of the heading a fragment names, by the two slug rules of `src/docs.rs`."""
    for i, (_, text, _) in enumerate(heads):
        for rule in (slug, github_slug):
            want, have = rule(frag), rule(text)
            if want and (have == want or have.startswith(want + "-")):
                return i
    return None


_heads = {}


def headings_of(base, path):
    """A document's headings, read once; None when it does not read."""
    key = (str(base), path)
    if key not in _heads:
        try:
            _heads[key] = headings((base / path).read_text(errors="replace"))
        except (OSError, UnicodeDecodeError):
            _heads[key] = None
    return _heads[key]


def stores():
    """(repo directory, label) for every store, most pins first."""
    found = []
    for store in sorted(CODE_ROOT.glob("*/docs/meshwork")):
        repo = store.parent.parent
        n = sum(len(pins(fm)) for fm, _ in documents(store))
        t = sum(1 for _ in documents(store))
        found.append((-n, -t, repo.name, repo))
    found.sort()
    letters = iter(string.ascii_uppercase + string.ascii_lowercase)
    return [(repo, TOOL if repo == REPO else next(letters)) for _, _, _, repo in found]


def project_label(labels, project_dir_name):
    """The label of the store a transcript project directory belongs to, or None."""
    mangle = lambda p: re.sub(r"[^A-Za-z0-9]", "-", str(p))
    for repo, label in labels:
        if project_dir_name == mangle(repo):
            return label
    return None
