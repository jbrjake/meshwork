//! A session's view of its own work: who it is, what it has filed, closed
//! and written to, and whether a task it files `from` one it holds is a
//! step of that one. The acts are kept in a per-clone ledger under the gitignored
//! `.cache/`, beside the verify approvals — never in a task file. Who
//! filed or closed a task is a question only the session asks, and only
//! while it runs; a task's own lines stay as every reader knows them, and
//! losing the ledger costs a count and nothing else.

use crate::parse::{ParsedTask, Status};
use std::path::{Path, PathBuf};

/// The session author: `MESHWORK_AUTHOR`, which the shim sets per agent
/// session. A store's `default_author` is not one — it is a standing name,
/// and a tally for it would count everything that name ever did.
pub(super) fn author() -> Result<Option<String>, String> {
    let Some(author) = std::env::var("MESHWORK_AUTHOR")
        .ok()
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
    else {
        return Ok(None);
    };
    if author.contains(']') || author.contains('\n') {
        return Err("author must not contain `]` or newlines — it delimits the format".into());
    }
    crate::cli::reject_controls("author", &author, false)?;
    Ok(Some(author))
}

/// Who a claim is made as: the one chain `start` and `prime` both read.
pub(super) struct Claimant {
    pub(super) name: String,
    /// The name is the store's `default_author`: a person's standing name,
    /// shared by every session with no author of its own.
    pub(super) standing: bool,
}

impl Claimant {
    /// What a standing name cannot do, said wherever a claim is read
    /// under one.
    pub(super) const STANDING: &'static str = "the store's default author \u{2014} no session \
        author is set, so this session cannot be told apart from another under that name";

    /// `--as`, then `MESHWORK_AUTHOR`, then the store's `default_author`.
    pub(super) fn resolve(root: &Path, flag: Option<&str>) -> Result<Option<Self>, String> {
        let standing = flag.is_none() && author()?.is_none();
        Ok(super::notes::resolve_author(root, flag)?.map(|name| Self { name, standing }))
    }
}

/// What a session did to a task.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Act {
    Filed,
    Closed,
    /// Any other change to the task's file: a field, a transition, a
    /// comment, an edge, a refused close's attempt line.
    Wrote,
}

impl Act {
    fn word(self) -> &'static str {
        match self {
            Self::Filed => "filed",
            Self::Closed => "closed",
            Self::Wrote => "wrote",
        }
    }
}

/// One `author TAB act TAB id` record per line.
fn ledger_path(root: &Path) -> PathBuf {
    root.join("docs")
        .join("meshwork")
        .join(".cache")
        .join("session-ledger")
}

/// Note the session's act on each id. Nothing is noted without a session
/// author, and a ledger that cannot be written is a warning: the verb has
/// done its work, and the cache is never a dependency.
pub(super) fn record(root: &Path, author: Option<&str>, act: Act, ids: &[&str]) {
    use std::io::Write as _;
    let Some(author) = author else { return };
    let path = ledger_path(root);
    let written = path
        .parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|()| {
            std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(&path)
        })
        .and_then(|mut f| {
            ids.iter()
                .try_for_each(|id| writeln!(f, "{author}\t{}\t{id}", act.word()))
        });
    if let Err(e) = written {
        eprintln!("warning: could not note the session's work: {e}");
    }
}

/// Note that the session changed `id`'s file. The verbs that write one
/// call this once the write has landed; with no session author, or
/// outside a store, nothing is noted.
pub(super) fn note_write(id: &str) {
    let (Ok(root), Ok(Some(author))) = (crate::cli::require_store_root(), author()) else {
        return;
    };
    record(&root, Some(&author), Act::Wrote, &[id]);
}

/// [`note_write`] for a verb that wrote many files in one call.
pub(super) fn note_writes(root: &Path, ids: &[String]) {
    let Ok(Some(author)) = author() else { return };
    let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
    record(root, Some(&author), Act::Wrote, &ids);
}

/// The distinct ids `author` has an `act` on — any act when `None` — in
/// the order first noted.
fn noted(root: &Path, author: &str, act: Option<Act>) -> Vec<String> {
    let mut ids: Vec<String> = Vec::new();
    let text = std::fs::read_to_string(ledger_path(root)).unwrap_or_default();
    for line in text.lines() {
        let mut fields = line.split('\t');
        let (Some(who), Some(what), Some(id)) = (fields.next(), fields.next(), fields.next())
        else {
            continue;
        };
        let wanted = act.is_none_or(|act| what == act.word());
        if who == author && wanted && !ids.iter().any(|seen| seen == id) {
            ids.push(id.to_string());
        }
    }
    ids
}

/// Every task `author` wrote to — filed, closed or changed — in the order
/// first written: what `lint --session` reports on.
pub(super) fn written(root: &Path, author: &str) -> Vec<String> {
    noted(root, author, None)
}

/// The task's status as its file says now; `None` when it cannot be read.
fn status_of(tasks_dir: &Path, id: &str) -> Option<Status> {
    match crate::archive::locate(tasks_dir, id)?.parse() {
        ParsedTask::Valid(task) => Some(task.status),
        ParsedTask::Invalid(_) => None,
    }
}

/// The tasks `author` closed that are done now — a task reopened since is
/// not a closed task, whoever closed it before.
fn closed_here(root: &Path, author: &str) -> Vec<String> {
    let tasks_dir = root.join("docs").join("meshwork");
    noted(root, author, Some(Act::Closed))
        .into_iter()
        .filter(|id| status_of(&tasks_dir, id) == Some(Status::Done))
        .collect()
}

/// `this session: 4 filed, 2 closed` — tasks, never transitions.
pub(super) struct Tally {
    filed: usize,
    closed: usize,
}

impl Tally {
    /// Count for `author`; `None` when there is no session author.
    pub(super) fn read(root: &Path, author: Option<&str>) -> Option<Self> {
        let author = author?;
        Some(Self {
            filed: noted(root, author, Some(Act::Filed)).len(),
            closed: closed_here(root, author).len(),
        })
    }

    pub(super) fn line(&self) -> String {
        format!("this session: {} filed, {} closed", self.filed, self.closed)
    }

    pub(super) fn json(&self) -> serde_json::Value {
        serde_json::json!({ "filed": self.filed, "closed": self.closed })
    }
}

/// `session` for a `--json` payload: the counts, or null with no author.
pub(super) fn tally_json(tally: Option<&Tally>) -> serde_json::Value {
    tally.map_or(serde_json::Value::Null, Tally::json)
}

/// A `from:` target the session holds: one that is doing, or one it closed.
pub(super) struct InHand {
    id: String,
    closed_here: bool,
    /// How many of the tasks just filed name it.
    filed: usize,
}

/// Which of the `from:` targets just filed against are tasks in hand. A
/// target in another repo is never one, and neither is finished work this
/// session did not close — filing from that is ordinary provenance.
pub(super) fn in_hand(root: &Path, froms: &[&str], author: Option<&str>) -> Vec<InHand> {
    let tasks_dir = root.join("docs").join("meshwork");
    let closed = author.map_or_else(Vec::new, |a| closed_here(root, a));
    let mut found: Vec<InHand> = Vec::new();
    for from in froms {
        if let Some(seen) = found.iter_mut().find(|h| h.id == *from) {
            seen.filed += 1;
            continue;
        }
        if from.contains('#') {
            continue;
        }
        let closed_here = closed.iter().any(|id| id == from);
        if closed_here || status_of(&tasks_dir, from) == Some(Status::Doing) {
            found.push(InHand {
                id: (*from).to_string(),
                closed_here,
                filed: 1,
            });
        }
    }
    found
}

impl InHand {
    /// The question, worded for one task or several. It informs; nothing
    /// is refused.
    pub(super) fn line(&self) -> String {
        let id = &self.id;
        match (self.filed, self.closed_here) {
            (1, false) => format!(
                "from {id}, which is doing — is this a step of it? Finish it there, or keep \
                 the new task if it is separate work."
            ),
            (1, true) => format!(
                "from {id}, which this session closed — was this a step of it? Reopen it and \
                 finish there, or keep the new task if it is separate work."
            ),
            (n, false) => format!(
                "{n} filed from {id}, which is doing — are these steps of it? Finish them \
                 there, or keep the new tasks if they are separate work."
            ),
            (n, true) => format!(
                "{n} filed from {id}, which this session closed — were these steps of it? \
                 Reopen it and finish them there, or keep the new tasks if they are separate \
                 work."
            ),
        }
    }

    pub(super) fn json(&self) -> serde_json::Value {
        serde_json::json!({
            "id": self.id,
            "held": if self.closed_here { "closed-this-session" } else { "doing" },
            "filed": self.filed,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ledger_counts_distinct_ids_per_author_and_act() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        assert!(
            noted(root, "a", Some(Act::Filed)).is_empty(),
            "no ledger, no count"
        );
        record(root, Some("a"), Act::Filed, &["x-1", "x-2"]);
        record(root, Some("a"), Act::Filed, &["x-1"]);
        record(root, Some("a"), Act::Closed, &["x-2"]);
        record(root, Some("b"), Act::Filed, &["x-3"]);
        record(root, None, Act::Filed, &["x-4"]);
        assert_eq!(noted(root, "a", Some(Act::Filed)), ["x-1", "x-2"]);
        assert_eq!(noted(root, "a", Some(Act::Closed)), ["x-2"]);
        assert_eq!(noted(root, "b", Some(Act::Filed)), ["x-3"]);
        assert!(noted(root, "b", Some(Act::Closed)).is_empty());
    }

    #[test]
    fn written_is_every_act_and_a_write_is_no_filing() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        record(root, Some("a"), Act::Wrote, &["x-9"]);
        record(root, Some("a"), Act::Filed, &["x-1"]);
        record(root, Some("a"), Act::Closed, &["x-1"]);
        record(root, Some("a"), Act::Wrote, &["x-1", "x-9"]);
        record(root, Some("b"), Act::Wrote, &["x-3"]);
        assert_eq!(written(root, "a"), ["x-9", "x-1"]);
        assert_eq!(written(root, "b"), ["x-3"]);
        assert_eq!(
            noted(root, "a", Some(Act::Filed)),
            ["x-1"],
            "the tally is unmoved"
        );
    }
}
