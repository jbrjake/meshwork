//! Lint engine (PLAN 0.9): every structural check the spec names — schema
//! warnings (MW-A6), cycles (MW-B2), cross-repo parents (MW-B3), blocked
//! without reason (MW-E1), duplicate IDs (MW-A4), union-merge damage and
//! dangling edges (MW-I2), byte budgets (MW-A5/K3), parent rollup (MW-B7).
//! Pure analysis: repairs live in the CLI's `--fix`.

use crate::parse::{ParsedTask, Status, Task};
use crate::store::RepoStore;
use std::collections::BTreeMap;

/// Finding severity: errors fail lint (exit 1), warnings don't.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    /// Must be repaired (by `--fix` or a human).
    Error,
    /// Should be looked at; never blocks.
    Warning,
}

impl Severity {
    /// Lowercase label for output.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Severity::Error => "error",
            Severity::Warning => "warning",
        }
    }
}

/// One lint finding, sortable into a stable report order.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Finding {
    /// Error or warning.
    pub severity: Severity,
    /// Stable kebab-case code (`cycle-needs`, `duplicate-id`, …).
    pub code: String,
    /// Task id or file name the finding is about.
    pub subject: String,
    /// Human-readable detail.
    pub message: String,
}

pub(crate) fn finding(severity: Severity, code: &str, subject: &str, message: String) -> Finding {
    Finding {
        severity,
        code: code.to_string(),
        subject: subject.to_string(),
        message,
    }
}

/// mw-06j1wqe: days of dated silence before a doing task reads as rot.
/// Shared with prime's weather annotation — one number, both surfaces.
pub const STALE_DOING_DAYS: i64 = 3;

/// Description byte budget (MW-A5: ~2KB, bytes — never lines).
const DESCRIPTION_BUDGET: usize = 2048;
/// Whole-file growth signal (§15.5): usually means the task should split.
const FILE_BUDGET: u64 = 64 * 1024;
/// Attachment excerpt-first threshold (MW-K3).
const ATTACHMENT_BUDGET: u64 = 1024 * 1024;

/// Run every check over a loaded store; findings come back fully sorted
/// (errors first, then code, then subject) for stable output and goldens.
#[must_use]
pub fn lint_store(store: &RepoStore) -> Vec<Finding> {
    let mut out = Vec::new();
    let valid: Vec<&Task> = store
        .entries
        .iter()
        .filter_map(|e| match &e.parsed {
            ParsedTask::Valid(t) => Some(t.as_ref()),
            ParsedTask::Invalid(_) => None,
        })
        .collect();
    let ids: Vec<&str> = valid.iter().map(|t| t.id.as_str()).collect();

    check_alias(store, &mut out);
    check_session(store, &mut out);
    check_gitattributes(store, &mut out);
    check_files(store, &mut out);
    check_duplicate_ids(&valid, &mut out);
    check_edges(&valid, &ids, &mut out);
    check_cycles(&valid, &mut out);
    check_lifecycle(&valid, &mut out);
    check_budgets(store, &valid, &mut out);
    check_misplaced(store, &mut out);
    check_archive(store, &mut out);
    check_docs(store, &valid, &mut out);
    crate::lint_tail::check(store, &mut out);
    crate::lint_verify::check(store, &valid, &mut out);
    crate::lint_covers::check(store, &mut out);
    crate::lint_prose::check(&valid, &mut out);
    crate::lint_views::check(store, &mut out);
    crate::lint_shim::check(store, &mut out);

    out.sort();
    out.dedup();
    out
}

/// MW-F3 (mw-8r1a): a live task's `docs:` links must resolve — file and
/// anchor both — or drill-through dead-ends exactly when a session reaches
/// for it. Terminal tasks are history; their pointers may rot silently.
fn check_docs(store: &RepoStore, valid: &[&Task], out: &mut Vec<Finding>) {
    for t in valid {
        if matches!(t.status, Status::Done | Status::Dropped) {
            continue;
        }
        // A link naming the task's own `exists` deliverable is the work,
        // not a dead link (mw-4n00yte): silent until the file appears.
        let deliverables: Vec<String> = match t.verify.as_deref().map(crate::verify_dsl::classify) {
            Some(crate::verify_dsl::Classified::Dsl(preds)) => preds
                .into_iter()
                .filter_map(|p| match p {
                    crate::verify_dsl::Predicate::Exists { path } => Some(path),
                    _ => None,
                })
                .collect(),
            _ => Vec::new(),
        };
        for link in &t.docs {
            let Some(err) = crate::docs::resolve(&store.root, link).error else {
                continue;
            };
            let own = link.split('#').next().unwrap_or(link);
            let code = match err {
                crate::docs::LinkError::Unreadable { .. }
                    if deliverables.iter().any(|d| d == own) =>
                {
                    continue;
                }
                crate::docs::LinkError::Unreadable { .. } => "doc-missing",
                crate::docs::LinkError::AnchorMissing { .. } => "anchor-missing",
                crate::docs::LinkError::Escapes { .. } => "path-escape",
                crate::docs::LinkError::RepoUnknown { .. } => "doc-repo-unknown",
                // No registry or no checkout here: unverifiable, not
                // wrong — a finding would fire in every registry-less run.
                crate::docs::LinkError::RepoUnavailable { .. } => continue,
            };
            out.push(finding(
                Severity::Warning,
                code,
                &t.id,
                format!("docs: {link} — {err} (show --docs will dead-end)"),
            ));
        }
    }
}

/// The canonical union lines absent from the store's `.gitattributes`
/// (mw-mtn4hp8). A required line counts as present when some line names the
/// same pattern and carries `merge=union` among its attributes — extra
/// attributes or spacing don't void the property. Shared by the lint check
/// and the CLI's `--fix` restore.
#[must_use]
pub fn missing_union_lines(root: &std::path::Path) -> Vec<&'static str> {
    let text = std::fs::read_to_string(root.join("docs").join("meshwork").join(".gitattributes"))
        .unwrap_or_default();
    crate::store::GITATTRIBUTES
        .lines()
        .filter(|required| {
            let pattern = required.split_whitespace().next().unwrap_or_default();
            !text.lines().any(|l| {
                let mut toks = l.split_whitespace();
                toks.next() == Some(pattern) && toks.any(|t| t == "merge=union")
            })
        })
        .collect()
}

/// mw-mtn4hp8: the committed union attribute is the whole concurrency
/// mechanism (FORMAT.md Merge semantics) — a clone that lost it fails
/// invisibly at the first concurrent edit, so absence is an ERROR.
fn check_gitattributes(store: &RepoStore, out: &mut Vec<Finding>) {
    let missing = missing_union_lines(&store.root);
    if !missing.is_empty() {
        out.push(finding(
            Severity::Error,
            "gitattributes-union",
            ".gitattributes",
            format!(
                "missing `{}` — merge=union is the store's whole concurrency \
                 mechanism; lint --fix restores it",
                missing.join("`, `")
            ),
        ));
    }
}

/// mw-a6jdf5s: the alias is `[a-z0-9]+` — ID recovery takes the first two
/// dash-segments of an invalid file's stem, so a dashed alias corrupts
/// recovery for every task in the store.
fn check_alias(store: &RepoStore, out: &mut Vec<Finding>) {
    let alias = &store.config.alias;
    if !crate::id::valid_alias(alias) {
        out.push(finding(
            Severity::Error,
            "alias-charset",
            "config.toml",
            format!(
                "alias `{alias}` must match [a-z0-9]+ — a dash or uppercase \
                 corrupts ID recovery from invalid files"
            ),
        ));
    }
}

/// A handoff line written where nothing reads it: a key under `[session]`
/// that is not the one read (most likely that one, misspelled), or the key
/// itself under another table or none (the table misspelled, or its header
/// left out). The owner drew a line and no session keeps it. No reader
/// fails on a key it does not know, so this is where it is said, and as an
/// error: among a store's standing warnings it would not be seen.
fn check_session(store: &RepoStore, out: &mut Vec<Finding>) {
    let key = crate::store::HANDOFF_ABOVE_TOKENS;
    let belongs = format!("the store's line is `[session] {key}`");
    let mut report = |found: String| {
        let message = format!("{found} — {belongs}");
        out.push(finding(
            Severity::Error,
            "config-unknown-key",
            "config.toml",
            message,
        ));
    };
    for unread in store.config.unread_session_keys() {
        report(format!("`[session]` holds `{unread}`, which nothing reads"));
    }
    for table in &store.config.stray_handoff_lines {
        let place = if table.is_empty() {
            "no table".to_string()
        } else {
            format!("`[{table}]`")
        };
        report(format!("`{key}` is under {place}, where nothing reads it"));
    }
}

/// Invalid rows (parse / union damage) + parse warnings (schema, MW-A6).
fn check_files(store: &RepoStore, out: &mut Vec<Finding>) {
    for entry in &store.entries {
        match &entry.parsed {
            ParsedTask::Invalid(inv) => {
                let code = if inv.error.contains("duplicate frontmatter key") {
                    "duplicate-key"
                } else {
                    "parse"
                };
                out.push(finding(Severity::Error, code, &inv.id, inv.error.clone()));
            }
            ParsedTask::Valid(t) => {
                for w in &t.warnings {
                    let code = if w.contains("unknown frontmatter key") {
                        "unknown-key"
                    } else {
                        "schema"
                    };
                    out.push(finding(Severity::Warning, code, &t.id, w.clone()));
                }
            }
        }
    }
}

/// Parallel clones CAN mint the same ID (MW-A4); post-merge lint owns it.
fn check_duplicate_ids(valid: &[&Task], out: &mut Vec<Finding>) {
    let mut by_id: BTreeMap<&str, usize> = BTreeMap::new();
    for t in valid {
        *by_id.entry(t.id.as_str()).or_default() += 1;
    }
    for (id, n) in by_id {
        if n > 1 {
            out.push(finding(
                Severity::Error,
                "duplicate-id",
                id,
                format!("{n} files claim this id — lint --fix re-slugs one"),
            ));
        }
    }
}

/// Cross-repo parents (MW-B3) and dangling same-repo refs (MW-I2).
/// Cross-repo needs/relates are the registry's business (M2), not dangling.
fn check_edges(valid: &[&Task], ids: &[&str], out: &mut Vec<Finding>) {
    let exists = |target: &str| ids.contains(&target);
    for t in valid {
        if let Some(parent) = &t.parent {
            if parent.contains('#') {
                out.push(finding(
                    Severity::Error,
                    "parent-crossrepo",
                    &t.id,
                    format!(
                        "parent `{parent}` crosses repos — hierarchy is per-repo; \
                         use sequence.md tranches"
                    ),
                ));
            } else if !exists(parent) {
                out.push(finding(
                    Severity::Error,
                    "dangling",
                    &t.id,
                    format!("parent `{parent}` does not exist here"),
                ));
            }
        }
        for n in &t.needs {
            if !n.contains('#') && !exists(n) {
                out.push(finding(
                    Severity::Error,
                    "dangling",
                    &t.id,
                    format!("needs `{n}` does not exist here"),
                ));
            }
        }
        for (kind, targets) in [
            ("relates", &t.relates),
            (
                "discovered-from",
                &t.discovered_from.clone().into_iter().collect::<Vec<_>>(),
            ),
        ] {
            for target in targets {
                if !target.contains('#') && !exists(target) {
                    out.push(finding(
                        Severity::Warning,
                        "dangling",
                        &t.id,
                        format!("{kind} `{target}` does not exist here"),
                    ));
                }
            }
        }
    }
}

/// DFS cycle detection on needs + parent, same-repo edges (MW-B2).
fn check_cycles(valid: &[&Task], out: &mut Vec<Finding>) {
    for (code, edges) in [
        ("cycle-needs", same_repo_edges(valid, |t| t.needs.clone())),
        (
            "cycle-parent",
            same_repo_edges(valid, |t| t.parent.clone().into_iter().collect()),
        ),
    ] {
        if let Some(path) = find_cycle(&edges) {
            out.push(finding(
                Severity::Error,
                code,
                path.first().map_or("", String::as_str),
                format!("cycle: {}", path.join(" → ")),
            ));
        }
    }
}

fn same_repo_edges(
    valid: &[&Task],
    get: impl Fn(&Task) -> Vec<String>,
) -> BTreeMap<String, Vec<String>> {
    valid
        .iter()
        .map(|t| {
            let mut targets = get(t);
            targets.retain(|x| !x.contains('#'));
            (t.id.clone(), targets)
        })
        .collect()
}

/// Smallest-keyed cycle path, if any (deterministic for goldens).
fn find_cycle(edges: &BTreeMap<String, Vec<String>>) -> Option<Vec<String>> {
    fn visit<'a>(
        node: &'a str,
        edges: &'a BTreeMap<String, Vec<String>>,
        path: &mut Vec<&'a str>,
        done: &mut Vec<&'a str>,
    ) -> Option<Vec<String>> {
        if let Some(pos) = path.iter().position(|n| *n == node) {
            let mut cycle: Vec<String> = path[pos..].iter().map(ToString::to_string).collect();
            cycle.push(node.to_string());
            return Some(cycle);
        }
        if done.contains(&node) {
            return None;
        }
        path.push(node);
        let hit = edges
            .get(node)
            .and_then(|targets| targets.iter().find_map(|t| visit(t, edges, path, done)));
        path.pop();
        done.push(node);
        hit
    }
    let mut done = Vec::new();
    edges
        .keys()
        .find_map(|n| visit(n, edges, &mut Vec::new(), &mut done))
}

/// blocked-without-reason (MW-E1), missing verify while live — open or
/// doing, where the missing definition of done bites hardest (MW-E2,
/// mw-dkwf26w) — done parents with live children (MW-B7).
fn check_lifecycle(valid: &[&Task], out: &mut Vec<Finding>) {
    let today = crate::clock::today();
    let live_children: BTreeMap<&str, Vec<&str>> = valid
        .iter()
        .filter(|t| matches!(t.status, Status::Open | Status::Doing | Status::Blocked))
        .filter_map(|t| Some((t.parent.as_deref()?, t.id.as_str())))
        .fold(BTreeMap::new(), |mut acc, (p, c)| {
            acc.entry(p).or_default().push(c);
            acc
        });
    for t in valid {
        if t.status == Status::Blocked
            && t.blocked_reason
                .as_deref()
                .is_none_or(|r| r.trim().is_empty())
        {
            out.push(finding(
                Severity::Error,
                "blocked-no-reason",
                &t.id,
                "blocked without blocked-reason — name the blocker + unblock condition".to_string(),
            ));
        }
        check_doing_rot(t, &today, out);
        check_unlogged_terminal(t, out);
        if matches!(t.status, Status::Open | Status::Doing) && t.verify.is_none() {
            out.push(finding(
                Severity::Warning,
                "no-verify",
                &t.id,
                format!(
                    "{} without verify: — close will demand --waive",
                    t.status.as_str()
                ),
            ));
        }
        if t.status == Status::Done {
            if let Some(children) = live_children.get(t.id.as_str()) {
                out.push(finding(
                    Severity::Warning,
                    "parent-rollup",
                    &t.id,
                    format!("done, but children still live: {}", children.join(", ")),
                ));
            }
        }
        if !matches!(t.status, Status::Doing | Status::Blocked)
            && t.claimed_by
                .as_deref()
                .is_some_and(|c| !c.trim().is_empty())
        {
            out.push(finding(
                Severity::Warning,
                "claim-stale",
                &t.id,
                format!(
                    "claimed-by on a {} task — claims live on doing/blocked; \
                     a transition should have released it",
                    t.status.as_str()
                ),
            ));
        }
        if let Some((a, b)) = double_claim(&t.log) {
            out.push(finding(
                Severity::Warning,
                "double-claim",
                &t.id,
                format!(
                    "claimed by {a} and {b} with no release between — parallel \
                     sessions started the same task; coordinate, never auto-resolve"
                ),
            ));
        }
        if matches!(t.status, Status::Done | Status::Dropped)
            && t.handoff.as_deref().is_some_and(|h| !h.trim().is_empty())
        {
            out.push(finding(
                Severity::Warning,
                "handoff-stale",
                &t.id,
                "handoff: on a closed task — the voice belongs on whatever is up next".to_string(),
            ));
        }
    }
}

/// mw-nfv26ss: a hand edit CAN flip `status:` — hand edits are legal —
/// but every CLI transition logs itself, so a terminal status with no
/// matching `→status` log entry is the signature of a flip that bypassed
/// close/drop. Unrepairable by --fix: the history is what's missing.
/// Import provenance is a legitimate birth certificate for terminal tasks.
fn check_unlogged_terminal(t: &Task, out: &mut Vec<Finding>) {
    let (verb, detail) = match t.status {
        Status::Done => ("close", ", so no verify ran"),
        Status::Dropped => ("drop", ""),
        _ => return,
    };
    let marker = format!("\u{2192}{}", t.status.as_str());
    if t.log
        .iter()
        .any(|e| e.contains(&marker) || e.contains("imported from TODO.md"))
    {
        return;
    }
    let status = t.status.as_str();
    out.push(finding(
        Severity::Warning,
        "status-unlogged",
        &t.id,
        format!(
            "{status} with no {marker} log entry — the status was flipped \
             without `{verb}`{detail}; reopen and {verb} it, or record the \
             transition in the log"
        ),
    ));
}

/// mw-06j1wqe: doing-rot. In the field the doing list only ever grew —
/// finished-in-fact tasks sat unclosed, unclaimed imports sat unowned,
/// and the digest normalized all of it. Warnings both; prime carries the
/// age on its weather lines.
fn check_doing_rot(t: &Task, today: &str, out: &mut Vec<Finding>) {
    if t.status != Status::Doing {
        return;
    }
    if t.claimed_by.as_deref().is_none_or(|c| c.trim().is_empty()) {
        out.push(finding(
            Severity::Warning,
            "doing-unclaimed",
            &t.id,
            "doing with no claimant — in-flight work needs an owner; \
             start --as claims it, or reopen to requeue"
                .to_string(),
        ));
    }
    if let Some(age) = t
        .last_activity_date()
        .and_then(|d| crate::clock::days_between(&d, today))
        .filter(|a| *a >= STALE_DOING_DAYS)
    {
        out.push(finding(
            Severity::Warning,
            "doing-stale",
            &t.id,
            format!(
                "doing with no dated activity for {age} days — close it, \
                 push it, or reopen to requeue; rot hides the real queue"
            ),
        ));
    }
}

/// Two different claimants in the log with no release (`→open`/`→done`/
/// `→dropped`) between them — union merge's signature for parallel starts
/// of one task (mw-tb6gdr9). Reported, never auto-resolved: which claim
/// wins is a human call.
fn double_claim(log: &[String]) -> Option<(String, String)> {
    let mut claims: Vec<&str> = Vec::new();
    for entry in log {
        let head = entry.lines().next().unwrap_or_default();
        if head.contains("\u{2192}doing") {
            if let Some(c) = head.split(" \u{2014} claimed by ").nth(1) {
                claims.push(c.trim());
            }
        } else if ["\u{2192}open", "\u{2192}done", "\u{2192}dropped"]
            .iter()
            .any(|m| head.contains(m))
        {
            claims.clear();
        }
    }
    let first = claims.first()?;
    claims
        .iter()
        .find(|c| *c != first)
        .map(|other| ((*first).to_string(), (*other).to_string()))
}

/// Terminal tasks belong in `archive/`, live tasks in the store root
/// (mw-45e2qf4); a hand-edit that flips status without moving the file
/// is mechanical damage `--fix` repairs.
fn check_misplaced(store: &RepoStore, out: &mut Vec<Finding>) {
    for entry in &store.entries {
        let ParsedTask::Valid(t) = &entry.parsed else {
            continue;
        };
        let terminal = matches!(t.status, Status::Done | Status::Dropped);
        let in_archive = entry.file_name.starts_with("archive/");
        if terminal && !in_archive {
            out.push(finding(
                Severity::Warning,
                "misplaced",
                &t.id,
                format!(
                    "{} but its file sits in the store root — terminal tasks live in archive/ (lint --fix moves it)",
                    t.status.as_str()
                ),
            ));
        } else if !terminal && in_archive {
            let where_ = if crate::archive::is_bundle_path(&entry.file_name) {
                "inside an archive bundle — live tasks belong in the store root (lint --fix splits it out and moves it)"
            } else {
                "in archive/ — live tasks belong in the store root (lint --fix moves it)"
            };
            out.push(finding(
                Severity::Warning,
                "misplaced",
                &t.id,
                format!("{} but its file sits {where_}", t.status.as_str()),
            ));
        }
    }
}

/// Loose archived files past the threshold (mw-bvxpeef): every closed
/// task is a file handle and a git path until `lint --fix` folds them
/// into bundles — a deliberate step, since the first bundle makes the
/// store format 2.
fn check_archive(store: &RepoStore, out: &mut Vec<Finding>) {
    let archive = crate::store::tasks_dir(&store.root).join(crate::store::ARCHIVE_SUBDIR);
    let loose = crate::archive::loose_singles(&archive).len();
    if loose >= crate::archive::LOOSE_THRESHOLD {
        out.push(finding(
            Severity::Warning,
            "archive-loose",
            "archive",
            format!(
                "{loose} archived tasks are loose files — lint --fix bundles them into \
                 archive/bundle-NNNN.md (the store becomes format 2; older binaries then refuse it)"
            ),
        ));
    }
}

/// Byte budgets (MW-A5/D5/K3, §15.5) + attachment paths exist.
fn check_budgets(store: &RepoStore, valid: &[&Task], out: &mut Vec<Finding>) {
    for entry in &store.entries {
        // A bundle's size is the archive's, not any one task's.
        if crate::archive::is_bundle_path(&entry.file_name) {
            continue;
        }
        let path = store
            .root
            .join("docs")
            .join("meshwork")
            .join(&entry.file_name);
        if let Ok(meta) = std::fs::metadata(&path) {
            if meta.len() > FILE_BUDGET {
                let subject = match &entry.parsed {
                    ParsedTask::Valid(t) => t.id.clone(),
                    ParsedTask::Invalid(inv) => inv.id.clone(),
                };
                out.push(finding(
                    Severity::Warning,
                    "file-size",
                    &subject,
                    format!("{} bytes >64KB — usually means split the task", meta.len()),
                ));
            }
        }
    }
    for t in valid {
        // A terminal task's description is history nobody will trim
        // (mw-4n00yte): the budget is pressure on live work only.
        let terminal = matches!(t.status, Status::Done | Status::Dropped);
        if !terminal && t.description.len() > DESCRIPTION_BUDGET {
            out.push(finding(
                Severity::Warning,
                "description-size",
                &t.id,
                format!(
                    "description {}B over the ~2KB budget — long design goes behind docs:",
                    t.description.len()
                ),
            ));
        }
        for rel in &t.attachments {
            // Confined to the store dir before any stat — the path is a
            // string from a merged task file (mw-2pz0zqc).
            let store_dir = store.root.join("docs").join("meshwork");
            let Ok(path) = crate::paths::confine(&store_dir, rel) else {
                out.push(finding(
                    Severity::Warning,
                    "path-escape",
                    &t.id,
                    format!("attachment `{rel}` escapes the repo — never read"),
                ));
                continue;
            };
            match std::fs::metadata(&path) {
                Err(_) => out.push(finding(
                    Severity::Warning,
                    "attachment-missing",
                    &t.id,
                    format!("attachment `{rel}` not found"),
                )),
                Ok(meta) if meta.len() > ATTACHMENT_BUDGET => out.push(finding(
                    Severity::Warning,
                    "attachment-size",
                    &t.id,
                    format!(
                        "attachment `{rel}` is {} bytes >1MB — excerpt it",
                        meta.len()
                    ),
                )),
                Ok(_) => {}
            }
        }
    }
}
