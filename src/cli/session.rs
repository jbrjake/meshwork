//! A session's view of its own work: who it is, what it has filed and
//! closed, and whether a task it files `from` one it holds is a step of
//! that one. The acts are kept in a per-clone ledger under the gitignored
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

/// What a session did to a task.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Act {
    Filed,
    Closed,
}

impl Act {
    fn word(self) -> &'static str {
        match self {
            Self::Filed => "filed",
            Self::Closed => "closed",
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

/// The distinct ids `author` has an `act` on, in the order first noted.
fn noted(root: &Path, author: &str, act: Act) -> Vec<String> {
    let mut ids: Vec<String> = Vec::new();
    let text = std::fs::read_to_string(ledger_path(root)).unwrap_or_default();
    for line in text.lines() {
        let mut fields = line.split('\t');
        let (Some(who), Some(what), Some(id)) = (fields.next(), fields.next(), fields.next())
        else {
            continue;
        };
        if who == author && what == act.word() && !ids.iter().any(|seen| seen == id) {
            ids.push(id.to_string());
        }
    }
    ids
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
    noted(root, author, Act::Closed)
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
            filed: noted(root, author, Act::Filed).len(),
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
            noted(root, "a", Act::Filed).is_empty(),
            "no ledger, no count"
        );
        record(root, Some("a"), Act::Filed, &["x-1", "x-2"]);
        record(root, Some("a"), Act::Filed, &["x-1"]);
        record(root, Some("a"), Act::Closed, &["x-2"]);
        record(root, Some("b"), Act::Filed, &["x-3"]);
        record(root, None, Act::Filed, &["x-4"]);
        assert_eq!(noted(root, "a", Act::Filed), ["x-1", "x-2"]);
        assert_eq!(noted(root, "a", Act::Closed), ["x-2"]);
        assert_eq!(noted(root, "b", Act::Filed), ["x-3"]);
        assert!(noted(root, "b", Act::Closed).is_empty());
    }
}
