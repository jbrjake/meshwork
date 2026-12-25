//! Verify-shaped lint checks, split from `lint.rs` at the 500-line
//! target: the static tier of verify hygiene. Trivially-satisfiable
//! verifies (mw-221f3jt), the migration-pressure pair (mw-4aqmf0t,
//! DESIGN §12b): `verify-shell` warns on legacy shell text — legal
//! forever behind the MW-E5 gate, but loud so stores drift toward the
//! DSL — and `verify-malformed` warns on keyword-led text that will
//! refuse at close — plus `verify-changed-since-approval` (mw-yyf1bab):
//! a live verify differing from what this clone approved, shown as
//! approved-vs-current, because the close-time re-approval prompt is
//! only a speed bump if the operator is clicking through. Warnings, but
//! for `cache-tracked`: the clone's approvals or runners came by a commit,
//! which is an error. Nothing here executes a verify.

use crate::lint::{finding, Finding, Severity};
use crate::parse::{Status, Task};
use crate::store::RepoStore;
use crate::verify_dsl::{classify, Classified, Predicate};

/// All verify-shaped checks over the live tasks.
pub(crate) fn check(store: &RepoStore, valid: &[&Task], out: &mut Vec<Finding>) {
    let runners_are_own = cache_tracked(store, out);
    for (t, approved) in changed_since_approval(store, valid) {
        let now = t.verify.as_deref().map(str::trim).unwrap_or_default();
        out.push(finding(
            Severity::Warning,
            "verify-changed-since-approval",
            &t.id,
            format!(
                "verify changed since this clone approved it — approved: \
                 `{approved}`, now: `{now}`; review the change (close --approve \
                 re-records)"
            ),
        ));
    }
    if runners_are_own {
        no_runner(store, valid, out);
    }
    for t in valid {
        if matches!(t.status, Status::Done | Status::Dropped) {
            continue;
        }
        let Some(v) = t.verify.as_deref().map(str::trim) else {
            continue;
        };
        if let Some(why) = trivial_reason(&store.root, v) {
            out.push(finding(
                Severity::Warning,
                "verify-trivial",
                &t.id,
                format!("verify `{v}` {why} — it cannot detect the work"),
            ));
        }
        let classified = classify(v);
        if let Some(pattern) = self_satisfying(store, t, v, &classified) {
            out.push(finding(
                Severity::Warning,
                "verify-self-satisfying",
                &t.id,
                format!(
                    "verify reads the task's own file for `{pattern}` — satisfiable by whoever \
                     writes the file (a heuristic: lint cannot know who); the sanctioned shape \
                     is the date-first director marker, `contains <own file> \
                     /^- 20[0-9]{{2}}-…/`"
                ),
            ));
        }
        if let Some(path) = missing_read_path(&store.root, v, &classified) {
            out.push(finding(
                Severity::Warning,
                "verify-path-missing",
                &t.id,
                format!(
                    "verify reads `{path}`, which does not exist — the task can never \
                     close until it appears; if the file moved, re-point the verify"
                ),
            ));
        }
        match classified {
            Classified::LegacyShell => out.push(finding(
                Severity::Warning,
                "verify-shell",
                &t.id,
                format!(
                    "verify `{v}` is legacy shell — runs only behind the per-clone \
                     approval gate; prefer the DSL (exists/absent/contains/run)"
                ),
            )),
            Classified::Malformed(why) => out.push(finding(
                Severity::Warning,
                "verify-malformed",
                &t.id,
                format!(
                    "verify `{v}` is keyword-led but does not parse ({why}) — close will refuse it"
                ),
            )),
            Classified::Dsl(_) => {}
        }
    }
}

/// `cache-tracked` (DESIGN §12b): the two files of `.cache/` whose word is
/// acted on, the approvals and the runners, are the clone's own only while
/// git tracks neither. One that came by a commit is refused where it would
/// be read, and is an error here whatever the tasks say. Returns whether
/// the runners are the clone's own: when they are not, every `run` is
/// unroutable for that one reason, which is this finding and no other.
fn cache_tracked(store: &RepoStore, out: &mut Vec<Finding>) -> bool {
    let mut own = |file: &str, foreign: Option<String>| {
        let own = foreign.is_none();
        out.extend(foreign.map(|why| {
            finding(
                Severity::Error,
                "cache-tracked",
                file,
                format!("not read: {why}"),
            )
        }));
        own
    };
    own(crate::trust::FILE, crate::trust::foreign(&store.root));
    own(crate::runner::FILE, crate::runner::foreign(&store.root))
}

/// `verify-no-runner` (MW-E7): a live task whose `run` no runner of this
/// clone satisfies cannot close here, and lint says so before a close
/// does. The clone's runners are read once, and only when some live
/// verify has a `run`. A clone's file that is not whole refuses every
/// `run`, so it is one finding on the file, in one line, and none on the
/// tasks.
fn no_runner(store: &RepoStore, valid: &[&Task], out: &mut Vec<Finding>) {
    let runs: Vec<(&Task, &str, Vec<Predicate>)> = valid
        .iter()
        .filter(|t| !matches!(t.status, Status::Done | Status::Dropped))
        .filter_map(|t| {
            let v = t.verify.as_deref().map(str::trim)?;
            match classify(v) {
                Classified::Dsl(preds)
                    if preds.iter().any(|p| matches!(p, Predicate::Run { .. })) =>
                {
                    Some((*t, v, preds))
                }
                _ => None,
            }
        })
        .collect();
    if runs.is_empty() {
        return;
    }
    let runners = match crate::runner::load(&store.root) {
        Ok(runners) => runners,
        Err(why) => {
            let brief: Vec<&str> = why.lines().filter(|l| !l.contains(" |")).collect();
            out.push(finding(
                Severity::Warning,
                "verify-no-runner",
                crate::runner::FILE,
                brief.join(": "),
            ));
            return;
        }
    };
    for (t, v, preds) in runs {
        if let Some(why) = crate::verify_route::unroutable_among(&runners, &preds) {
            out.push(finding(
                Severity::Warning,
                "verify-no-runner",
                &t.id,
                format!(
                    "verify `{v}`: {why} — the task cannot close in this clone; one that \
                     has the runner can"
                ),
            ));
        }
    }
}

/// mw-c3s9209: the first path a verify *reads* that is absent from the
/// tree — a `contains <path>` predicate, or a plain legacy `grep … <path>`
/// with no shell plumbing. Such a task can never close and looks like
/// unfinished work. `exists` is excluded by definition (an absent
/// artifact is that verify's red state), and an `exists` arm in the same
/// verify declares its path a deliverable (mw-x82yqq3): a `contains` or
/// `lacks` on that path is the content check on the work — an empty stub
/// must not pass — not a read of a file that moved, so it stays quiet
/// until the file appears. A path that escapes the repo is
/// `path-escape`'s finding, not this one.
fn missing_read_path(root: &std::path::Path, v: &str, classified: &Classified) -> Option<String> {
    let paths: Vec<String> = match classified {
        Classified::Dsl(preds) => {
            let declared: Vec<&str> = preds
                .iter()
                .filter_map(|p| match p {
                    Predicate::Exists { path } => Some(path.as_str()),
                    _ => None,
                })
                .collect();
            preds
                .iter()
                .filter_map(|p| match p {
                    Predicate::Contains { path, .. } | Predicate::Lacks { path, .. } => {
                        Some(path.clone())
                    }
                    _ => None,
                })
                .filter(|p| !declared.iter().any(|d| declares(d, p)))
                .collect()
        }
        Classified::LegacyShell => legacy_grep_path(v).into_iter().collect(),
        Classified::Malformed(_) => Vec::new(),
    };
    paths.into_iter().find(|p| {
        crate::paths::confine(root, p)
            .ok()
            .is_some_and(|abs| !abs.exists())
    })
}

/// Whether an `exists` arm's path names `read`: the same path, or — for
/// the one `*` the grammar allows in the last segment — the same parent
/// with the literal prefix and suffix around the star, exactly as the
/// executor matches it.
fn declares(exists: &str, read: &str) -> bool {
    if exists == read {
        return true;
    }
    let (dir, name) = exists.rsplit_once('/').unwrap_or((".", exists));
    let (read_dir, read_name) = read.rsplit_once('/').unwrap_or((".", read));
    let Some((prefix, suffix)) = name.split_once('*') else {
        return false;
    };
    dir == read_dir
        && read_name.len() >= prefix.len() + suffix.len()
        && read_name.starts_with(prefix)
        && read_name.ends_with(suffix)
}

/// mw-xb9prd6: the pattern a verify looks for in the task's own file,
/// when that pattern is not the date-first director marker — a `contains`
/// (or a bare legacy grep) on the file the author writes is satisfiable
/// by the author. Lexical: it judges the shape, never the intent.
fn self_satisfying(
    store: &RepoStore,
    t: &Task,
    v: &str,
    classified: &Classified,
) -> Option<String> {
    let own = store
        .entries
        .iter()
        .find(|e| matches!(&e.parsed, crate::parse::ParsedTask::Valid(x) if x.id == t.id))
        .map(|e| format!("docs/meshwork/{}", e.file_name))?;
    let is_own = |path: &str| path.trim_start_matches("./") == own;
    let date_first = |pattern: &str| opens_with_a_year(pattern.trim_matches(['/', '"', '\'']));
    match classified {
        Classified::Dsl(preds) => preds.iter().find_map(|p| match p {
            Predicate::Contains { path, pattern } if is_own(path) => {
                let text = match pattern {
                    crate::verify_dsl::Pattern::Literal(s) => s.clone(),
                    crate::verify_dsl::Pattern::Regex(s) => format!("/{s}/"),
                };
                (!date_first(&text)).then_some(text)
            }
            _ => None,
        }),
        Classified::LegacyShell => {
            let path = legacy_grep_path(v)?;
            if !is_own(&path) {
                return None;
            }
            let args: Vec<&str> = v
                .split_whitespace()
                .skip(1)
                .filter(|t| !t.starts_with('-'))
                .collect();
            let pattern = (args.len() >= 2).then(|| args[args.len() - 2])?;
            (!date_first(pattern)).then(|| pattern.trim_matches(['"', '\'']).to_string())
        }
        Classified::Malformed(_) => None,
    }
}

/// Whether a pattern's line opens with a year and a `-`: the dated line
/// only an append can match. Before the year it may anchor and take a
/// list dash and space (`^`, `-`, a space, `\s`, each with `*` or `+`).
/// The year is four digits however the pattern spells them — a digit,
/// `[0-9]` or `\d`, alone or counted (`20[0-9]{2}`, `\d{4}`) — since a
/// literal year stops matching when the year turns. Two digits and a run
/// of digits and dashes (`20[0-9-]+`) is the same line, written looser.
fn opens_with_a_year(pattern: &str) -> bool {
    let mut rest = pattern;
    while let Some(after) = ["^", "-", " ", "\\s", "*", "+"]
        .iter()
        .find_map(|lead| rest.strip_prefix(lead))
    {
        rest = after;
    }
    let mut digits = 0;
    while digits < 4 {
        let run = ["[0-9-]", "[-0-9]"]
            .iter()
            .find_map(|r| rest.strip_prefix(r));
        if let Some(repeated) = run {
            return digits >= 2 && repeated.starts_with(['+', '*', '{']);
        }
        let after = if let Some(after) = ["[0-9]", "\\d"].iter().find_map(|d| rest.strip_prefix(d))
        {
            after
        } else if rest.as_bytes().first().is_some_and(u8::is_ascii_digit) {
            &rest[1..]
        } else {
            return false;
        };
        let counted = after
            .strip_prefix('{')
            .and_then(|braced| braced.split_once('}'))
            .and_then(|(count, tail)| Some((count.parse::<usize>().ok()?, tail)));
        let (count, after) = counted.unwrap_or((1, after));
        digits += count;
        rest = after;
    }
    digits == 4 && rest.starts_with('-')
}

/// The file a bare `grep [flags] <pattern> <path>` reads, when the text
/// is exactly that shape — any pipe, chain, redirect or expansion makes
/// it someone's real gate, unjudged.
fn legacy_grep_path(v: &str) -> Option<String> {
    if v.contains(['|', ';', '&', '<', '>', '$', '`', '(', ')']) {
        return None;
    }
    let toks: Vec<&str> = v.split_whitespace().collect();
    let (&"grep", rest) = toks.split_first()? else {
        return None;
    };
    let args: Vec<&str> = rest
        .iter()
        .copied()
        .filter(|t| !t.starts_with('-'))
        .collect();
    let path = (args.len() >= 2).then(|| args[args.len() - 1])?;
    Some(path.trim_matches(['"', '\'']).to_string())
}

/// mw-yyf1bab: live tasks whose current verify differs from the newest
/// text this clone approved, with that approved text. Empty when no
/// approvals are recorded (fresh clone, hash-era file, CI). A task whose
/// file is dirty in the working tree is skipped (mw-4n00yte): an
/// uncommitted edit was made on this clone, not arrived from elsewhere —
/// the finding waits for the commit; the close gate is untouched. Shared
/// with prime, which surfaces the ids as a session-start nudge.
pub(crate) fn changed_since_approval<'a>(
    store: &RepoStore,
    tasks: &[&'a Task],
) -> Vec<(&'a Task, String)> {
    let approved = crate::trust::approved_texts(&store.root);
    if approved.is_empty() {
        return Vec::new();
    }
    let dirty = dirty_ids(store);
    tasks
        .iter()
        .filter(|t| !matches!(t.status, Status::Done | Status::Dropped))
        .filter(|t| !dirty.contains(&t.id))
        .filter_map(|t| {
            let now = t.verify.as_deref()?.trim();
            let then = approved.get(&t.id)?;
            (then.trim() != now).then(|| (*t, then.clone()))
        })
        .collect()
}

/// Ids whose task file has uncommitted changes — `git status --porcelain`
/// over the store dir, mapped through the loaded entries. Any git failure
/// (no repo, no git) reads as nothing dirty.
fn dirty_ids(store: &RepoStore) -> std::collections::BTreeSet<String> {
    let Ok(out) = std::process::Command::new("git")
        .args([
            "status",
            "--porcelain",
            "--untracked-files=all",
            "--",
            "docs/meshwork",
        ])
        .current_dir(&store.root)
        .output()
    else {
        return std::collections::BTreeSet::new();
    };
    if !out.status.success() {
        return std::collections::BTreeSet::new();
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let files: std::collections::BTreeSet<&str> = text
        .lines()
        .filter_map(|l| l.get(3..))
        .map(|p| p.rsplit(" -> ").next().unwrap_or(p).trim_matches('"'))
        .filter_map(|p| p.strip_prefix("docs/meshwork/"))
        .collect();
    store
        .entries
        .iter()
        .filter(|e| files.contains(e.file_name.as_str()))
        .filter_map(|e| match &e.parsed {
            crate::parse::ParsedTask::Valid(t) => Some(t.id.clone()),
            crate::parse::ParsedTask::Invalid(_) => None,
        })
        .collect()
}

/// mw-221f3jt: why a verify is trivially satisfiable, if it is. Exact
/// shapes only: compound commands (`&&`, `|`, `;`) are someone's real
/// gate — unjudged. The start red-check (mw-175bn4c) is the dynamic
/// tier; this static tier never executes and never touches the gate.
fn trivial_reason(root: &std::path::Path, v: &str) -> Option<String> {
    let toks: Vec<&str> = v.split_whitespace().collect();
    let present =
        |path: &str| !path.starts_with('/') && !path.contains("..") && root.join(path).exists();
    match toks.as_slice() {
        ["true" | ":"] | ["exit", "0"] => Some("always exits 0".into()),
        ["echo", ..] => Some("echo always exits 0".into()),
        ["touch", ..] => Some("touch satisfies itself".into()),
        ["test", "-f" | "-e", path] | ["exists", path] if present(path) => {
            Some(format!("is already green ({path} exists today)"))
        }
        _ => None,
    }
}
