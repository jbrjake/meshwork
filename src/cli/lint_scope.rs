//! What a `lint` call was asked about: the whole store, one task, or the
//! tasks this session wrote to. A scope narrows the rows printed and the
//! repairs made — never the count under them, which is the whole store's,
//! so a clean scope is not mistaken for a clean store.

use crate::lint::Finding;
use crate::parse::ParsedTask;
use crate::store::RepoStore;

pub(super) enum Scope {
    /// Everything: every row, every repair.
    Store,
    /// The task named on the command line.
    Task(String),
    /// The tasks the session author wrote to, in the order first written.
    Session(Vec<String>),
}

impl Scope {
    /// Read the scope a call names. An id the store does not hold is
    /// refused, and so is `--session` with no session to speak of.
    pub(super) fn resolve(
        store: &RepoStore,
        id: Option<&str>,
        session: bool,
    ) -> Result<Self, String> {
        let held = |id: &str| {
            store.entries.iter().any(|e| match &e.parsed {
                ParsedTask::Valid(t) => t.id == id,
                ParsedTask::Invalid(inv) => inv.id == id,
            })
        };
        if let Some(id) = id {
            if !held(id) {
                return Err(format!("{id} not found"));
            }
            return Ok(Self::Task(id.to_string()));
        }
        if !session {
            return Ok(Self::Store);
        }
        let Some(author) = super::session::author()? else {
            return Err(
                "--session needs a session author: MESHWORK_AUTHOR names the session, and the \
                 committed shim sets it for an agent session"
                    .to_string(),
            );
        };
        let mut tasks = super::session::written(&store.root, &author);
        tasks.retain(|id| held(id));
        Ok(Self::Session(tasks))
    }

    /// The tasks in scope; `None` for the whole store.
    pub(super) fn tasks(&self) -> Option<&[String]> {
        match self {
            Self::Store => None,
            Self::Task(id) => Some(std::slice::from_ref(id)),
            Self::Session(ids) => Some(ids),
        }
    }

    /// Whether a repair to this task's file is this call's to make.
    pub(super) fn holds(&self, id: &str) -> bool {
        self.tasks()
            .is_none_or(|tasks| tasks.iter().any(|t| t == id))
    }

    /// Whether a finding belongs in the report: it is about a task in
    /// scope, or it names one — a collision or a stale citation sits on
    /// the other task and is still this one's doing.
    pub(super) fn shows(&self, finding: &Finding) -> bool {
        self.tasks().is_none_or(|tasks| {
            tasks
                .iter()
                .any(|id| names(&finding.subject, id) || names(&finding.message, id))
        })
    }

    /// How a scoped report's summary line opens, `rows` being the rows
    /// printed above it; `None` for the whole store, whose line is its
    /// counts alone.
    pub(super) fn counted(&self, rows: usize) -> Option<String> {
        let what = match self {
            Self::Store => return None,
            Self::Task(id) => crate::cli::sanitize(id),
            Self::Session(ids) => format!("the {} task(s) this session touched", ids.len()),
        };
        Some(format!("{rows} finding(s) for {what}"))
    }
}

/// Whether `text` carries `id` as a whole id: not the head of a longer
/// one (`zz-ab1` in `zz-ab12`), not the tail of one. A file name led by
/// the id (`zz-ab1-fix-the-door.md`) names it.
fn names(text: &str, id: &str) -> bool {
    let part_of_id = |c: char| c.is_ascii_alphanumeric();
    text.match_indices(id).any(|(at, _)| {
        let before = text[..at].chars().next_back();
        let after = text[at + id.len()..].chars().next();
        !before.is_some_and(|c| part_of_id(c) || c == '-') && !after.is_some_and(part_of_id)
    })
}

#[cfg(test)]
mod tests {
    use super::names;

    #[test]
    fn an_id_is_named_whole_or_not_at_all() {
        assert!(names("zz-ab1", "zz-ab1"));
        assert!(names("seq 10 is shared with zz-ab1, zz-cd2", "zz-ab1"));
        assert!(names("zz-ab1-fix-the-door.md", "zz-ab1"));
        assert!(names("handoff cites `work#zz-ab1`.", "zz-ab1"));
        assert!(!names("zz-ab12", "zz-ab1"), "the head of a longer id");
        assert!(!names("xzz-ab1", "zz-ab1"), "the tail of a longer id");
        assert!(!names("a-zz-ab1", "zz-ab1"));
        assert!(!names("nothing here", "zz-ab1"));
    }
}
