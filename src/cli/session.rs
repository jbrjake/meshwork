//! A session's view of its own work: who it is, what it has filed and
//! closed, and whether a task it files `from` one it holds is a step of
//! that one. Everything is read back from the log lines `add` and `close`
//! mint — `created by <author>`, `… — closed by <author>` — so the counts
//! are the store's, with no state of their own.

use crate::grammar::LogEntry;
use crate::parse::{parse_log_line, ParsedTask, Status, Task};
use std::path::Path;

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

/// The log text `add` mints: `created`, or `created by <author>`.
pub(super) fn created_note(author: Option<&str>) -> String {
    author.map_or_else(|| "created".to_string(), |a| format!("created by {a}"))
}

/// What a `→done` note carries after its outcome and ahead of its anchor:
/// nothing, or ` — closed by <author>`.
pub(super) fn closed_by(author: Option<&str>) -> String {
    author.map_or_else(String::new, |a| format!(" — closed by {a}"))
}

/// The closer a `→done` note names. The anchor, when present, trails it.
fn closer_of(note: &str) -> Option<&str> {
    let (_, tail) = note.rsplit_once(" — closed by ")?;
    Some(match tail.rsplit_once(" @ ") {
        Some((who, anchor))
            if !anchor.is_empty() && anchor.chars().all(|c| c.is_ascii_hexdigit() || c == '+') =>
        {
            who
        }
        _ => tail,
    })
}

fn entries(task: &Task) -> Vec<LogEntry> {
    task.log.iter().map(|l| parse_log_line(l)).collect()
}

fn filed_by(task: &Task, author: &str) -> bool {
    let note = created_note(Some(author));
    entries(task)
        .iter()
        .any(|e| e.to.is_none() && e.note.as_deref() == Some(note.as_str()))
}

/// Done now, and the close that made it so was this author's — a task
/// reopened since is not a closed task, whoever closed it before.
fn closed_by_author(task: &Task, author: &str) -> bool {
    task.status == Status::Done
        && entries(task)
            .iter()
            .rev()
            .find(|e| e.to == Some(Status::Done))
            .and_then(|e| e.note.as_deref())
            .and_then(closer_of)
            == Some(author)
}

/// `this session: 4 filed, 2 closed` — tasks, never transitions.
pub(super) struct Tally {
    filed: usize,
    closed: usize,
}

impl Tally {
    /// Count the store for `author`; `None` when there is no session
    /// author, or the store cannot be read — the verb has already done its
    /// work and a count is not worth failing it.
    pub(super) fn read(root: &Path, author: Option<&str>) -> Option<Self> {
        let author = author?;
        let store = crate::store::load_repo(root).ok()?;
        let tasks = store.entries.iter().filter_map(|e| match &e.parsed {
            ParsedTask::Valid(t) => Some(t),
            ParsedTask::Invalid(_) => None,
        });
        let mut tally = Self {
            filed: 0,
            closed: 0,
        };
        for task in tasks {
            tally.filed += usize::from(filed_by(task, author));
            tally.closed += usize::from(closed_by_author(task, author));
        }
        Some(tally)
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

/// A `from:` target the session holds: one it is doing, or one it closed.
pub(super) struct InHand {
    id: String,
    closed_here: bool,
    /// How many of the tasks just filed name it.
    filed: usize,
}

/// Which of the `from:` targets just filed against are tasks in hand. A
/// target in another repo is never one, and neither is finished work this
/// session did not close — filing from that is ordinary provenance.
pub(super) fn in_hand(tasks_dir: &Path, froms: &[&str], author: Option<&str>) -> Vec<InHand> {
    let mut found: Vec<InHand> = Vec::new();
    for from in froms {
        if let Some(seen) = found.iter_mut().find(|h| h.id == *from) {
            seen.filed += 1;
            continue;
        }
        if from.contains('#') {
            continue;
        }
        let Some(ParsedTask::Valid(task)) =
            crate::archive::locate(tasks_dir, from).map(|l| l.parse())
        else {
            continue;
        };
        let closed_here = author.is_some_and(|a| closed_by_author(&task, a));
        if task.status == Status::Doing || closed_here {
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
    fn closer_is_read_ahead_of_the_anchor() {
        for (note, who) in [
            ("verify exit 0 — closed by claude (s1)", Some("claude (s1)")),
            (
                "verify exit 0 — closed by claude (s1) @ 1a2b3c4",
                Some("claude (s1)"),
            ),
            (
                "verify exit 0 — closed by claude (s1) @ 1a2b3c4+12",
                Some("claude (s1)"),
            ),
            ("waived: a — closed by b — closed by jo @ abcd", Some("jo")),
            ("verify exit 0 — closed by me @ home", Some("me @ home")),
            ("verify exit 0 @ 1a2b3c4", None),
            ("verify exit 0", None),
        ] {
            assert_eq!(closer_of(note), who, "{note}");
        }
    }
}
