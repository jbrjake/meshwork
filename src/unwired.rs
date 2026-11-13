//! Unwired mentions around one task, read from the parsed store: the live
//! tasks that name it, or that it names, with no edge of any kind between
//! the two. This is `lint`'s `implicit-edge` asked from one task's side.
//! `start` asks it at every pick-up, where planning the `mentions` view
//! would cost more than the rest of the verb, so the answer is computed
//! here from the tasks already parsed and the SQL behind the finding stays
//! the specification —
//! `e2e::start_unwired_listing_matches_implicit_edge_without_views` holds
//! the two equal.

use crate::parse::{parse_log_line, ParsedTask, Status, Task};
use crate::pulse::mentioned_gids;
use crate::store::RepoStore;
use std::collections::{BTreeMap, BTreeSet};

/// How a log note `lint --fix` wrote begins: machine provenance, never a
/// missing edge.
const FIX_NOTE: &str = "lint --fix:";

/// The far end of an unwired mention, as a listing shows a task.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unwired {
    /// The task's id.
    pub id: String,
    /// Its status as the frontmatter spells it.
    pub status: String,
    /// Its title.
    pub title: String,
}

/// The live tasks that name `id`, or that it names, with no edge between
/// them. Sorted by id; each task once, whichever way the mention runs.
/// Nothing when `id` is not a live task of this store.
#[must_use]
pub fn around(store: &RepoStore, id: &str) -> Vec<Unwired> {
    let live: BTreeMap<String, &Task> = store
        .entries
        .iter()
        .filter_map(|entry| match &entry.parsed {
            ParsedTask::Valid(t) if is_live(t.status) => Some((store.gid(&t.id), &**t)),
            _ => None,
        })
        .collect();
    let own = store.gid(id);
    let Some(me) = live.get(&own) else {
        return Vec::new();
    };
    let everyone: BTreeSet<String> = live.keys().cloned().collect();
    let only_me = BTreeSet::from([own.clone()]);
    let named = names(store, me, &everyone);
    let wired = edge_targets(store, me);
    live.iter()
        .filter(|(gid, task)| {
            **gid != own
                && !wired.contains(*gid)
                && !edge_targets(store, task).contains(&own)
                && (named.contains(*gid)
                    || (carries(task, id) && names(store, task, &only_me).contains(&own)))
        })
        .map(|(_, task)| Unwired {
            id: task.id.clone(),
            status: task.status.as_str().to_string(),
            title: task.title.clone(),
        })
        .collect()
}

fn is_live(status: Status) -> bool {
    matches!(status, Status::Open | Status::Doing | Status::Blocked)
}

/// Every gid `task` declares an edge to, of any kind.
fn edge_targets(store: &RepoStore, task: &Task) -> BTreeSet<String> {
    task.needs
        .iter()
        .chain(&task.parent)
        .chain(&task.discovered_from)
        .chain(&task.relates)
        .chain(&task.answers)
        .map(|target| crate::tables::qualify_ref(store, target))
        .collect()
}

/// Whether any prose of `task` holds `id` at all — the cheap test ahead of
/// tokenizing it. A mention is a token equal to the id, bare or behind its
/// `repo#`, so prose that names it contains it.
fn carries(task: &Task, id: &str) -> bool {
    task.handoff.as_deref().is_some_and(|h| h.contains(id))
        || task.description.contains(id)
        || task.comments.iter().any(|c| c.text.contains(id))
        || task.log.iter().any(|line| line.contains(id))
}

/// The gids among `known` that `task` names where `implicit-edge` counts a
/// mention: its handoff, its body, a comment — and its log, only when some
/// note `lint --fix` did not write carries the id.
fn names(store: &RepoStore, task: &Task, known: &BTreeSet<String>) -> BTreeSet<String> {
    let own = store.gid(&task.id);
    let scan = |text: &str| mentioned_gids(text, &store.repo, &own, known);
    let mut out: BTreeSet<String> = BTreeSet::new();
    if let Some(handoff) = &task.handoff {
        out.extend(scan(handoff));
    }
    out.extend(scan(&task.description));
    for comment in &task.comments {
        out.extend(scan(&comment.text));
    }
    let notes: Vec<String> = task
        .log
        .iter()
        .filter_map(|line| parse_log_line(line).note)
        .collect();
    for gid in notes.iter().flat_map(|note| scan(note)) {
        let bare = gid.split_once('#').map_or(gid.as_str(), |(_, id)| id);
        let by_hand = |note: &String| !note.starts_with(FIX_NOTE) && note.contains(bare);
        if notes.iter().any(by_hand) {
            out.insert(gid);
        }
    }
    out
}
