//! A stated focus for the queue. `ready` and `prime` take the same flags;
//! a task is in scope when every flag given holds for it, and each verb
//! says what the scope was and how many ready tasks fall outside it. The
//! ready set and its order stay the frozen SQL's — a scope only drops
//! rows from it.

use crate::parse::{Status, Task};
use crate::store::RepoStore;
use std::collections::{BTreeMap, BTreeSet};

#[derive(clap::Args, Default)]
pub(crate) struct ScopeArgs {
    /// Only tasks in this category or beneath it — whole segments:
    /// `docs` takes `docs/api`, never `docs-old`.
    #[arg(long, value_name = "PREFIX")]
    cat: Option<String>,
    /// Only tasks carrying this label.
    #[arg(long, value_name = "LABEL")]
    label: Option<String>,
    /// Only this task and the tasks beneath it, at any depth.
    #[arg(long, value_name = "ID")]
    under: Option<String>,
    /// Only work owed to this repo: tasks that answer its asks, and tasks
    /// its live tasks need.
    #[arg(long = "for", value_name = "REPO")]
    for_repo: Option<String>,
}

/// The store's parseable tasks — what a scope is resolved against.
pub(crate) fn valid_tasks(store: &RepoStore) -> Vec<&Task> {
    store
        .entries
        .iter()
        .filter_map(|e| match &e.parsed {
            crate::parse::ParsedTask::Valid(t) => Some(t.as_ref()),
            crate::parse::ParsedTask::Invalid(_) => None,
        })
        .collect()
}

/// The flags, resolved against the store.
pub(crate) struct Scope<'a> {
    args: &'a ScopeArgs,
    /// `--under`'s task and every task beneath it.
    subtree: Option<BTreeSet<&'a str>>,
    /// The tasks `--for`'s repo is owed.
    owed: Option<BTreeSet<&'a str>>,
}

/// `root` and every task whose `parent:` chain reaches it. The store
/// promises no parents-before-children order, so sweep until nothing
/// joins.
fn subtree<'a>(tasks: &[&'a Task], root: &str) -> Result<BTreeSet<&'a str>, String> {
    let Some(root) = tasks.iter().find(|t| t.id == root) else {
        return Err(format!("--under: no task {root} in this store"));
    };
    let mut inside = BTreeSet::from([root.id.as_str()]);
    loop {
        let before = inside.len();
        for t in tasks {
            if t.parent.as_deref().is_some_and(|p| inside.contains(p)) {
                inside.insert(t.id.as_str());
            }
        }
        if inside.len() == before {
            return Ok(inside);
        }
    }
}

/// Every name `repo` goes by. With a registry that is its entry's name
/// and aliases, `None` when the registry holds no such repo; with no
/// registry it is the name as given.
fn names_of(registry: Option<&crate::registry::Registry>, repo: &str) -> Option<Vec<String>> {
    let Some(registry) = registry else {
        return Some(vec![repo.to_string()]);
    };
    let (entry, _) = registry.resolve(repo)?;
    let mut names = vec![entry.name.clone()];
    names.extend(entry.aliases.iter().cloned());
    Some(names)
}

/// The tasks of this store (`me`) that `repo` is owed: each one that
/// answers an ask of that repo's, and each one a live task in that repo
/// needs. The second half is in the other store's files, so it wants the
/// union; with none, what answers that repo's asks is all one store sees.
fn owed_to<'a>(
    tasks: &[&'a Task],
    repo: &str,
    me: &str,
    union: Option<&[RepoStore]>,
) -> Result<BTreeSet<&'a str>, String> {
    let registry = crate::registry::quiet_load().ok().flatten();
    let Some(theirs) = names_of(registry.as_ref(), repo) else {
        return Err(format!("--for: no repo {repo} in the registry"));
    };
    let mine = names_of(registry.as_ref(), me).unwrap_or_else(|| vec![me.to_string()]);
    let named = |names: &[String], gid: &str| {
        gid.split_once('#')
            .is_some_and(|(repo, _)| names.iter().any(|n| n == repo))
    };
    let mut owed: BTreeSet<&str> = tasks
        .iter()
        .filter(|t| t.answers.as_deref().is_some_and(|gid| named(&theirs, gid)))
        .map(|t| t.id.as_str())
        .collect();
    let their_stores = union
        .unwrap_or_default()
        .iter()
        .filter(|s| theirs.contains(&s.repo));
    for waiting in their_stores
        .flat_map(valid_tasks)
        .filter(|t| matches!(t.status, Status::Open | Status::Doing | Status::Blocked))
    {
        for need in waiting.needs.iter().filter(|need| named(&mine, need)) {
            let id = need.split_once('#').map_or("", |(_, id)| id);
            owed.extend(tasks.iter().find(|t| t.id == id).map(|t| t.id.as_str()));
        }
    }
    Ok(owed)
}

impl<'a> Scope<'a> {
    /// `None` when no flag was given: the queue is whole. `me` is this
    /// store's repo name and `union` every registered store, when there
    /// is a registry — what `--for` reads.
    ///
    /// # Errors
    /// `--under` names no task of this store, or `--for` no repo of the
    /// registry — a typo must not read as an empty queue.
    pub(crate) fn resolve(
        args: &'a ScopeArgs,
        tasks: &[&'a Task],
        me: &str,
        union: Option<&[RepoStore]>,
    ) -> Result<Option<Self>, String> {
        let a = args;
        if [&a.cat, &a.label, &a.under, &a.for_repo]
            .iter()
            .all(|flag| flag.is_none())
        {
            return Ok(None);
        }
        let subtree = a
            .under
            .as_deref()
            .map(|root| subtree(tasks, root))
            .transpose()?;
        let owed = a
            .for_repo
            .as_deref()
            .map(|repo| owed_to(tasks, repo, me, union))
            .transpose()?;
        Ok(Some(Self {
            args,
            subtree,
            owed,
        }))
    }

    /// Every flag given holds for `t`. A task with no category is in no
    /// category.
    fn holds(&self, t: &Task) -> bool {
        let cat = self.args.cat.as_deref().is_none_or(|prefix| {
            t.category
                .as_deref()
                .is_some_and(|c| crate::tables::category_matches(c, prefix.trim_end_matches('/')))
        });
        let label = self
            .args
            .label
            .as_deref()
            .is_none_or(|l| t.labels.iter().any(|have| have == l));
        let inside = |ids: &Option<BTreeSet<&str>>| {
            ids.as_ref().is_none_or(|ids| ids.contains(t.id.as_str()))
        };
        cat && label && inside(&self.subtree) && inside(&self.owed)
    }

    /// The ready rows inside the scope, in the order they came.
    pub(crate) fn narrow(&self, ready: &[Vec<String>], tasks: &[&Task]) -> Vec<Vec<String>> {
        let by_id: BTreeMap<&str, &Task> = tasks.iter().map(|t| (t.id.as_str(), *t)).collect();
        ready
            .iter()
            .filter(|row| by_id.get(row[0].as_str()).is_some_and(|t| self.holds(t)))
            .cloned()
            .collect()
    }

    /// The flags as one would type them, in one order however they came.
    fn flags(&self) -> String {
        let a = self.args;
        [
            ("--cat", &a.cat),
            ("--label", &a.label),
            ("--under", &a.under),
            ("--for", &a.for_repo),
        ]
        .iter()
        .filter_map(|(flag, value)| value.as_deref().map(|v| format!("{flag} {v}")))
        .collect::<Vec<_>>()
        .join(" ")
    }

    /// `scope: --cat docs — 2 of 14 ready (12 outside)`: what the queue
    /// was narrowed to, and what the reader is not being shown.
    pub(crate) fn line(&self, inside: usize, ready: usize) -> String {
        format!(
            "scope: {} \u{2014} {inside} of {ready} ready ({} outside)",
            self.flags(),
            ready.saturating_sub(inside)
        )
    }

    fn json(&self, inside: usize, ready: usize) -> serde_json::Value {
        let a = self.args;
        serde_json::json!({ "cat": a.cat, "label": a.label, "under": a.under,
            "for": a.for_repo, "ready_outside": ready.saturating_sub(inside) })
    }
}

/// `scope` for a `--json` payload: the flags and the count outside, or
/// null for the whole queue.
pub(crate) fn json(scope: Option<&Scope>, inside: usize, ready: usize) -> serde_json::Value {
    scope.map_or(serde_json::Value::Null, |s| s.json(inside, ready))
}
