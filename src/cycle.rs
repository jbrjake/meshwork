//! The edge that would close a cycle, found before it is written. `lint`
//! reports a cycle that is already in the store (`lint::check_cycles`);
//! this is the question the write verbs ask first.

use crate::parse::{ParsedTask, Task};
use crate::store::RepoStore;
use std::collections::{BTreeMap, VecDeque};

/// Directed edges of one kind: a task id to the ids it points at.
pub type Edges = BTreeMap<String, Vec<String>>;

/// The same-repo `needs` edges of every task that parses, archive included
/// — the set `lint` walks, so a verb refuses exactly what `lint` would
/// report.
#[must_use]
pub fn needs_edges(store: &RepoStore) -> Edges {
    edges_of(store, |t| t.needs.clone())
}

/// The `parent` edge of every task that parses: child to parent.
#[must_use]
pub fn parent_edges(store: &RepoStore) -> Edges {
    edges_of(store, |t| t.parent.iter().cloned().collect())
}

fn edges_of(store: &RepoStore, targets: impl Fn(&Task) -> Vec<String>) -> Edges {
    store
        .entries
        .iter()
        .filter_map(|e| match &e.parsed {
            ParsedTask::Valid(t) => {
                let mut to = targets(t);
                to.retain(|id| !id.contains('#'));
                Some((t.id.clone(), to))
            }
            ParsedTask::Invalid(_) => None,
        })
        .collect()
}

/// The loop a new edge `from → to` closes, when `to` already reaches
/// `from`: `from, to, …, from`, by the shortest way back. `None` when the
/// edge is safe. An edge already on a cycle that does not pass through
/// `from` is not this edge's doing and is not reported.
#[must_use]
pub fn closing(edges: &Edges, from: &str, to: &str) -> Option<Vec<String>> {
    if from == to {
        return Some(vec![from.to_string(), from.to_string()]);
    }
    // Breadth-first from `to`; `via` holds how each task was first reached
    // and doubles as the visited set, so a cycle elsewhere ends the walk.
    let mut via: BTreeMap<&str, &str> = BTreeMap::new();
    let mut queue: VecDeque<&str> = VecDeque::from([to]);
    while let Some(node) = queue.pop_front() {
        for next in edges.get(node).into_iter().flatten() {
            let next = next.as_str();
            if next == to || via.contains_key(next) {
                continue;
            }
            via.insert(next, node);
            if next == from {
                let mut back = vec![from];
                let mut at = from;
                while let Some(prev) = via.get(at) {
                    back.push(prev);
                    at = prev;
                }
                back.push(from);
                back.reverse();
                return Some(back.into_iter().map(str::to_string).collect());
            }
            queue.push_back(next);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::{closing, Edges};

    fn edges(pairs: &[(&str, &[&str])]) -> Edges {
        pairs
            .iter()
            .map(|(k, v)| {
                (
                    (*k).to_string(),
                    v.iter().map(ToString::to_string).collect(),
                )
            })
            .collect()
    }

    #[test]
    fn closing_names_the_shortest_way_back() {
        let e = edges(&[("a", &["b"]), ("b", &["c", "d"]), ("d", &["c"])]);
        assert_eq!(
            closing(&e, "c", "a"),
            Some(vec!["c".into(), "a".into(), "b".into(), "c".into()])
        );
        assert_eq!(closing(&e, "a", "c"), None, "a diamond is no cycle");
        assert_eq!(closing(&e, "a", "a"), Some(vec!["a".into(), "a".into()]));
    }

    #[test]
    fn closing_ends_on_a_cycle_it_is_not_part_of() {
        let e = edges(&[("p", &["q", "r"]), ("q", &["p"]), ("r", &["p"])]);
        assert_eq!(closing(&e, "x", "p"), None);
    }
}
