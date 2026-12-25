#!/usr/bin/env python3
"""Shared pieces of the session-survey pipeline (scripts/survey/README.md). Not run directly.

Nothing here names a project. The scrub map, the task-id aliases and each repo's pin history are
derived when the index is built: sibling directories of this checkout, their
`docs/meshwork/config.toml` alias, and `git log` over their `.meshwork-version`. State lives in
$SURVEY_WORK, which must sit outside the repository — the index holds private prompt text.
"""
import json
import os
import re
import subprocess
import sys
from datetime import datetime, timezone

HERE = os.path.dirname(os.path.abspath(__file__))
SCRIPTS = os.path.dirname(HERE)
REPO = os.path.dirname(SCRIPTS)
TOOL = os.path.basename(REPO)
CODE_ROOT = os.path.dirname(REPO)
PROJECTS = os.path.expanduser(os.environ.get("CLAUDE_PROJECTS", "~/.claude/projects"))
SLUG = re.sub(r"[^A-Za-z0-9]", "-", CODE_ROOT)      # how Claude Code names the code root's project dir
KEEP = {TOOL, "portfolio"}                           # the tracker's own vocabulary: never scrubbed
NEW = ("on", "tool")                                 # era values that count as "on the target release"

SYSREM = re.compile(r"<system-reminder>.*?</system-reminder>", re.S)
# records typed `user` that are not the director typing: wrappers, hook output, subagent hand-backs,
# compaction summaries, cross-session messages
WRAPPERS = ("<command-name>", "<local-command-caveat>", "<local-command-stdout>", "<bash-input>",
            "<bash-stdout>", "<bash-stderr>", "<task-notification>", "<user-prompt-submit-hook>",
            "<command-message>", "Caveat:", "[Request interrupted", "<agent-message",
            "This session is being continued from a previous conversation", "[Subagent hand-back]",
            "<teammate-message", "<local-command-stderr>", "<cross-session-message")
KEYWORDS = re.compile(r"\b(tasks?|asks?|asked|requests?|meshwork|why|um+)\b", re.I)
OPENER = re.compile(r"^\s*continue\s+work", re.I)
# the lines the tracker prints at a transition (start, close, add, drop, dep add, prime, ready, asks)
HINTS = (
    ("start-docs", r"docs: \d+ linked — show \S+ --docs prints"),
    ("start-mentions", r"--relates <that>` if it can"),
    ("start-held", r"is already doing — claimed by"),
    ("close-filed-open", r"filed from it, still open \(\d+\)"),
    ("close-needed-it", r"needed it \(\d+\)"),
    ("session-count", r"this session: \d+ filed, \d+ closed"),
    ("add-from-step", r"(?:is|was) this a step of it\?"),
    ("drop-way-back", r"way back: `reopen"),
    ("dep-on-ask", r"relates is the edge"),
    ("director-questions", r"questions to put to the director"),
    ("scope", r"scope: --(?:cat|label|under|for)\b"),
    ("asks-next", r"the oldest answered: read what it was told"),
    ("left-in-doing", r"started in other sessions \d+h\+ ago, still doing"),
    ("context-rule", r"mind your context: at 75%"),
)
HINT_RX = re.compile("|".join(f"(?:{rx})" for _, rx in HINTS))
MW_Q = re.compile(r"meshwork\s+(?:--\S+\s+(?:\"[^\"]*\"|'[^']*'|\S+)\s+)*(?:portfolio\s+)?q\b")
SQL_FEATURES = [(k, re.compile(v, re.I)) for k, v in (
    ("join", r"\bjoin\b"), ("group", r"\bgroup\s+by\b"), ("with", r"\bwith\s+\w+\s+as\b"),
    ("window", r"\bover\s*\("), ("subq", r"\(\s*select\b"), ("case", r"\bcase\s+when\b"),
    ("having", r"\bhaving\b"), ("union", r"\bunion\b"),
    ("agg", r"\b(?:count|sum|avg|min|max|array_agg|string_agg)\s*\("), ("exists", r"\b(?:not\s+)?exists\b"),
    ("unnest", r"\bunnest\b"), ("date", r"\b(?:date_trunc|date_part|interval|now\(\)|to_timestamp)\b"))]


# What `close` prints when it closes: `<id> <from>→done (verify exit 0)` or `(waived: …)` on a line of
# its own, `"closed": true` under --json, and for a session author `this session: N filed, M closed`
# last. A task's log line reads `- <stamp> doing→done — verify exit 0`, so `show` of a closed task
# prints `→done` and closes nothing: only these shapes count, and only in the output of a `close`.
CLOSED = re.compile(r'^[a-z0-9]+-[a-z0-9]+ [a-z]+→done \(|"closed":\s*true', re.M)
CLOSE_TALLY = re.compile(r"this session: \d+ filed, (\d+) closed")


def closes(ran_close, output, so_far):
    """A session's closes after one tracker command's output: `so_far` unless the command ran `close`."""
    if not ran_close:
        return so_far
    n = so_far + len(CLOSED.findall(output))
    for tally in CLOSE_TALLY.findall(output):          # a close piped through `tail` shows only this line
        n = max(n, int(tally))
    return n


def work():
    w = os.environ.get("SURVEY_WORK")
    if not w:
        sys.exit("set SURVEY_WORK to a directory outside the repository (the index holds private prompt text)")
    w = os.path.realpath(os.path.expanduser(w))
    if os.path.commonpath([w, os.path.realpath(REPO)]) == os.path.realpath(REPO):
        sys.exit("SURVEY_WORK must not be inside the repository")
    os.makedirs(os.path.join(w, "out", "tmp"), exist_ok=True)
    return w


def text_of(content):
    if isinstance(content, str):
        return content
    if isinstance(content, list):
        return "\n".join(b.get("text", "") for b in content if isinstance(b, dict) and b.get("type") == "text")
    return ""


def clip(s, n):
    s = s if isinstance(s, str) else json.dumps(s)
    s = s.strip()
    return s if len(s) <= n else s[:n] + f" …[+{len(s) - n}]"


# ---- deriving the meta block (index.py calls this once) ----

def project_name(slug):
    """The sibling-repo name a project directory belongs to, 'code-root', or None."""
    if slug == SLUG:
        return "code-root"
    return slug[len(SLUG) + 1:] if slug.startswith(SLUG + "-") else None


def _letters(i):
    s = ""
    while True:
        s = chr(65 + i % 26) + s
        i = i // 26 - 1
        if i < 0:
            return s


def pin_history(repo_dir):
    """[[utc_iso_minute, version], …] — every value `.meshwork-version` has held, oldest first."""
    try:
        out = subprocess.run(["git", "-C", repo_dir, "log", "--follow", "--format=@%cI", "-p", "--",
                              ".meshwork-version"], capture_output=True, text=True, timeout=30).stdout
    except Exception:
        return []
    hist, when = [], None
    for line in out.splitlines():
        if re.match(r"@\d{4}-", line):
            when = datetime.fromisoformat(line[1:]).astimezone(timezone.utc).strftime("%Y-%m-%dT%H:%M")
        elif when and line.startswith("+") and not line.startswith("+++"):
            v = line[1:].strip()
            if re.match(r"v?\d+\.\d+", v):
                hist.append([when, v])
    return sorted(hist)


def tag_date(era):
    """UTC minute the first tag of a release line was made in this checkout, or '' when it has none."""
    out = subprocess.run(["git", "-C", REPO, "for-each-ref", "--sort=creatordate", "--format=%(creatordate:iso-strict)",
                          "refs/tags/v" + era.lstrip("v") + ".*"], capture_output=True, text=True).stdout.split()
    return datetime.fromisoformat(out[0]).astimezone(timezone.utc).strftime("%Y-%m-%dT%H:%M") if out else ""


def derive_meta(first_seen, era):
    """first_seen: {project name: earliest session start} for projects with transcripts."""
    sibs = sorted(d for d in os.listdir(CODE_ROOT)
                  if os.path.isdir(os.path.join(CODE_ROOT, d, ".git")) or d in first_seen)
    names = [n for n in sibs if n not in KEEP and n != "code-root" and not n.startswith(TOOL + "-")]
    names.sort(key=lambda n: (first_seen.get(n, "9"), n))      # letters follow first appearance
    labels = {n: _letters(i) for i, n in enumerate(names)}
    aliases, pins = {}, {}
    for n in sibs:
        cfg = os.path.join(CODE_ROOT, n, "docs", "meshwork", "config.toml")
        if os.path.exists(cfg):
            m = re.search(r'^\s*alias\s*=\s*"([a-z]{2,3})"', open(cfg, encoding="utf-8").read(), re.M)
            if m and (n in labels or n == "portfolio"):
                aliases[m.group(1)] = labels.get(n, "PF")
        if os.path.isdir(os.path.join(CODE_ROOT, n, ".git")):
            h = pin_history(os.path.join(CODE_ROOT, n))
            if h:
                pins[n] = h
    extra = {}                                                  # nicknames and personal strings, kept local
    path = os.path.join(work(), "scrub-extra.txt")
    if os.path.exists(path):
        for line in open(path, encoding="utf-8"):
            if "=" in line and not line.lstrip().startswith("#"):
                phrase, target = (x.strip() for x in line.split("=", 1))
                if phrase:                      # a target that is not a labelled repo still gets scrubbed
                    extra[phrase.lower()] = "director" if target in ("director", "owner") else "repo-" + labels.get(target, "other")
    return {"era": era, "labels": labels, "aliases": aliases, "pins": pins, "extra": extra,
            "user": os.path.basename(os.path.expanduser("~")), "tool_from": tag_date(era)}


# ---- reading the index ----

_META = _SCRUB = None


def meta():
    global _META
    if _META is None:
        _META = json.load(open(os.path.join(work(), "index.json")))["meta"]
    return _META


def repo_label(project):
    name = project_name(project)
    if name in (TOOL, "portfolio", "code-root"):
        return name
    lab = meta()["labels"].get(name) if name else None
    return "repo-" + lab if lab else "repo-?"


def era(label, start):
    """tool | tool-before | on | before | after | unknown — the line of the pin in force when the
    session started, against the target release (a repo can pin a release and go back); this
    checkout builds from source, so its sessions count from the line's first tag."""
    m = meta()
    if label == TOOL:
        return "tool" if start[:16] >= m.get("tool_from", "") else "tool-before"
    name = label if label == "portfolio" else next((n for n, lab in m["labels"].items() if "repo-" + lab == label), None)
    hist = m["pins"].get(name)
    if not hist:
        return "unknown"
    line = lambda v: tuple(int(x) for x in re.findall(r"\d+", v)[:2])
    cur = None
    for when, v in hist:
        if when <= start[:16]:
            cur = v
    if cur is None or line(cur) < line(m["era"]):
        return "before"
    return "on" if line(cur) == line(m["era"]) else "after"


def sessions():
    """Every indexed session, each with its `label` and `era`."""
    rows = json.load(open(os.path.join(work(), "index.json")))["sessions"]
    for r in rows:
        r["label"] = repo_label(r["project"])
        r["era"] = era(r["label"], r["start"])
    return rows


def scrub(s):
    """Replace sibling repo names, their task ids, and the director's name with neutral labels."""
    global _SCRUB
    if _SCRUB is None:
        m = meta()
        names = {n.lower(): "repo-" + lab for n, lab in m["labels"].items()}
        names.update(m["extra"])
        pat = "|".join((r"\b%s\b" if len(n) < 5 else "%s") % re.escape(n)
                       for n in sorted(names, key=len, reverse=True))
        ids = re.compile(r"(?<![A-Za-z0-9])(" + "|".join(m["aliases"]) + r")-([a-z0-9]{7})(?![a-z0-9])") \
            if m["aliases"] else None
        user = re.compile(r"\b%s\b" % re.escape(m["user"]), re.I)
        _SCRUB = (re.compile(pat, re.I) if pat else None, names, ids, m["aliases"], user)
    rx, names, ids, aliases, user = _SCRUB
    if rx:
        s = rx.sub(lambda mo: names[mo.group(0).lower()], s)
    if ids:
        s = ids.sub(lambda mo: f"{aliases[mo.group(1)]}-{mo.group(2)}", s)
    s = re.sub(r"/Users/[\w.-]+", "/Users/u", s)
    return user.sub("director", s)


def leak_patterns():
    """(names regex, foreign-id regex) for scanning anything written from the archive."""
    m = meta()
    words = list(m["labels"]) + [p for p, t in m["extra"].items()] + [m["user"]]
    ids = re.compile(r"(?<![A-Za-z0-9-])(?:" + "|".join(m["aliases"]) + r")-[a-z0-9]{7}(?![a-z0-9-])") \
        if m["aliases"] else None                    # hyphen guards keep "all-or-nothing" out of the report
    return re.compile("|".join(re.escape(w) for w in sorted(words, key=len, reverse=True)), re.I), ids
