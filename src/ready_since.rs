//! `attention.ready_since` in Rust (FORMAT.md §Views): the moment a task's
//! ready predicate last became true, from the parsed store. `ready` prints
//! an age from it, and the session `ready` runs in never registers the
//! views. The published SQL is the specification; the differential test
//! holds the two equal.
//!
//! Stamps go through the guard the views apply: one that does not conform
//! names no instant and is passed over, as `max` passes over a NULL.

use crate::parse::{ParsedTask, Status, Task};
use crate::store::RepoStore;
use crate::tables::qualify_ref;
use crate::views::stamp_secs;
use std::collections::BTreeMap;

/// A stamp as a task file writes it, and the instant it names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Moment {
    /// Epoch seconds, UTC.
    pub secs: i64,
    /// The stamp as written: a date, or a minute stamp.
    pub stamp: String,
}

/// The later of two moments; a tie keeps the first.
fn later(a: Option<Moment>, b: Option<Moment>) -> Option<Moment> {
    match (a, b) {
        (Some(a), Some(b)) => Some(if b.secs > a.secs { b } else { a }),
        (a, b) => a.or(b),
    }
}

fn moment(stamp: &str) -> Option<Moment> {
    stamp_secs(stamp).map(|secs| Moment {
        secs,
        stamp: stamp.to_string(),
    })
}

/// The latest transition of `task` into a status `wanted` accepts.
fn last_into(task: &Task, wanted: impl Fn(Status) -> bool) -> Option<Moment> {
    task.log
        .iter()
        .map(|line| crate::parse::parse_log_line(line))
        .filter(|entry| entry.to.is_some_and(&wanted))
        .filter_map(|entry| entry.date.as_deref().and_then(moment))
        .fold(None, |best, m| later(best, Some(m)))
}

/// For every valid task of the store, by id: the latest of its filing, its
/// own last transition into `open`, its last `needs:` target going
/// terminal and its last child going terminal — absent where no stamp
/// conforms. The view answers NULL for a task that is not ready; here that
/// is the caller's question, and `ready` asks only about its own rows.
#[must_use]
pub fn of_store(store: &RepoStore) -> BTreeMap<String, Moment> {
    let tasks: Vec<&Task> = store
        .entries
        .iter()
        .filter_map(|e| match &e.parsed {
            ParsedTask::Valid(t) => Some(&**t),
            ParsedTask::Invalid(_) => None,
        })
        .collect();
    let terminal = |s| matches!(s, Status::Done | Status::Dropped);
    // When each task last went terminal, by gid — what releases whoever
    // needs it, and whoever is its parent.
    let closed: BTreeMap<String, Moment> = tasks
        .iter()
        .filter_map(|t| last_into(t, terminal).map(|m| (store.gid(&t.id), m)))
        .collect();
    // The last child of each parent to go terminal, by the parent's gid.
    let mut children: BTreeMap<String, Moment> = BTreeMap::new();
    for t in &tasks {
        let (Some(parent), Some(at)) = (&t.parent, closed.get(&store.gid(&t.id))) else {
            continue;
        };
        let parent = qualify_ref(store, parent);
        let best = later(children.remove(&parent), Some(at.clone()));
        children.extend(best.map(|m| (parent, m)));
    }
    tasks
        .iter()
        .filter_map(|t| {
            let mut since = t.created.as_deref().and_then(moment);
            since = later(since, last_into(t, |s| s == Status::Open));
            for target in &t.needs {
                since = later(since, closed.get(&qualify_ref(store, target)).cloned());
            }
            since = later(since, children.get(&store.gid(&t.id)).cloned());
            since.map(|m| (t.id.clone(), m))
        })
        .collect()
}
