//! The strand read's model (DESIGN §9, "The strand read"): the scope a set
//! of seeds reaches over the loaded union, and the four tables the read
//! prints over it. Nothing here prints, and nothing stores a strand: its
//! scope is computed from the seeds on every read.
//!
//! The specification is SQL — the recursive clause, then one statement a
//! table, published in DESIGN. `graph::strand_rust_matches_its_sql` reads
//! them out of that document and holds this module's rows equal to theirs,
//! in their order: a difference is a bug on one side.
//!
//! The stores are the union as a `portfolio` verb loads it, every edge
//! target already under its repo's present name
//! (`registry::canonicalise_refs`), as the statements read it.

use crate::addressed::answers_of;
use crate::clock::stamp_of;
use crate::parse::{parse_log_line, ParsedTask, Status, Task};
use crate::store::RepoStore;
use crate::tables::qualify_ref;
use crate::views::stamp_secs;
use std::collections::{BTreeMap, BTreeSet};

/// What a strand is read from: any number of root tasks and of labels.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Seeds {
    /// Root tasks, each a `repo#id`.
    pub roots: Vec<String>,
    /// Labels: every task of any store that carries one is a seed.
    pub labels: Vec<String>,
}

impl Seeds {
    /// No root and no label.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.roots.is_empty() && self.labels.is_empty()
    }
}

/// One row of the size table: the members of one store in one status.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SizeRow {
    /// The store's registry name.
    pub repo: String,
    /// The status, as the `tasks` table carries it.
    pub status: String,
    /// Members of the scope there.
    pub n: i64,
}

/// One row of the umbrellas table: a member with children.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Umbrella {
    /// `repo#id`.
    pub gid: String,
    /// Its status.
    pub status: String,
    /// Its children that are done.
    pub done: i64,
    /// Its children.
    pub children: i64,
    /// The day it closed, `YYYY-MM-DD`, when it is done and its log dates
    /// the close.
    pub closed: Option<String>,
    /// The stores its open needs sit in, each with the tasks needed there,
    /// most needed first: a live task in another store than its own that
    /// it or a child of it needs while live itself, counted once.
    pub waits_on: Vec<(String, i64)>,
    /// Its title; `None` for a file that did not parse.
    pub title: Option<String>,
}

/// One row of the ready blockers table: a member a session could start
/// now that live members wait on. An ask out is never one; its answerer
/// holds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Blocker {
    /// `repo#id`.
    pub gid: String,
    /// Live members that need it, directly or through other live members.
    pub waiting: i64,
    /// Where it stands among its own store's ready tasks, from 1.
    pub place: i64,
    /// How many ready tasks that store has.
    pub queued: i64,
    /// Its claim, when a session holds one.
    pub claimed_by: Option<String>,
    /// Its title.
    pub title: String,
}

/// One row of the asks table: the live asks of the scope in one state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AskCount {
    /// `answered`, `being answered` or `unanswered`.
    pub state: &'static str,
    /// Live asks in that state.
    pub n: i64,
}

/// A strand as one read gives it: the scope, and the four tables over it,
/// each in the order its statement gives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Strand {
    /// Every member, a `repo#id`.
    pub scope: BTreeSet<String>,
    /// Size by store and status.
    pub size: Vec<SizeRow>,
    /// The umbrellas, live ones first.
    pub umbrellas: Vec<Umbrella>,
    /// The ready blockers, most waited on first.
    pub blockers: Vec<Blocker>,
    /// The live asks by the state of their answer.
    pub asks: Vec<AskCount>,
    /// The seeds that named nothing: a root no loaded store holds, a label
    /// no task carries. The scope is what the others reached, so a read
    /// that prints it with any of these says less than its seeds asked.
    pub missing: Seeds,
}

impl Strand {
    /// The members of the scope.
    #[must_use]
    pub fn tasks(&self) -> i64 {
        self.size.iter().map(|row| row.n).sum()
    }

    /// The members that are open, doing or blocked.
    #[must_use]
    pub fn live(&self) -> i64 {
        let live = self.size.iter().filter(|row| is_live(&row.status));
        live.map(|row| row.n).sum()
    }

    /// The stores the scope has a member in, by name.
    #[must_use]
    pub fn stores(&self) -> BTreeSet<&str> {
        self.size.iter().map(|row| row.repo.as_str()).collect()
    }
}

/// A `tasks` row of the union.
struct Row<'a> {
    repo: &'a str,
    /// As the table carries it: a status, or `invalid`.
    status: &'static str,
    /// The task, when its file parsed.
    task: Option<&'a Task>,
}

/// The union's rows and its `parent` and `needs` edges, each way round.
#[derive(Default)]
struct Union<'a> {
    rows: BTreeMap<String, Row<'a>>,
    /// A parent's children.
    children: BTreeMap<String, Vec<String>>,
    /// What a task needs.
    needs: BTreeMap<String, BTreeSet<String>>,
    /// What needs a task.
    dependents: BTreeMap<String, BTreeSet<String>>,
}

fn is_live(status: &str) -> bool {
    matches!(status, "open" | "doing" | "blocked")
}

fn count(n: usize) -> i64 {
    i64::try_from(n).unwrap_or(i64::MAX)
}

impl<'a> Union<'a> {
    /// Project the stores the way `tables` does: every file a row, an
    /// unparseable one under status `invalid`, and edges from valid tasks
    /// only, their targets qualified to gids.
    fn of(stores: &'a [RepoStore]) -> Self {
        let mut union = Self::default();
        for store in stores {
            let repo = store.repo.as_str();
            for entry in &store.entries {
                let task = match &entry.parsed {
                    ParsedTask::Valid(task) => &**task,
                    ParsedTask::Invalid(inv) => {
                        let row = Row {
                            repo,
                            status: "invalid",
                            task: None,
                        };
                        union.rows.insert(store.gid(&inv.id), row);
                        continue;
                    }
                };
                let gid = store.gid(&task.id);
                for need in &task.needs {
                    let target = qualify_ref(store, need);
                    let dependents = union.dependents.entry(target.clone()).or_default();
                    dependents.insert(gid.clone());
                    union.needs.entry(gid.clone()).or_default().insert(target);
                }
                if let Some(parent) = &task.parent {
                    let children = union.children.entry(qualify_ref(store, parent));
                    children.or_default().push(gid.clone());
                }
                let row = Row {
                    repo,
                    status: task.status.as_str(),
                    task: Some(task),
                };
                union.rows.insert(gid, row);
            }
        }
        union
    }

    /// Open, doing or blocked, and loaded.
    fn live(&self, gid: &str) -> bool {
        self.rows.get(gid).is_some_and(|row| is_live(row.status))
    }

    /// The live tasks `gid` needs.
    fn live_needs(&self, gid: &str) -> impl Iterator<Item = &String> {
        let needs = self.needs.get(gid).into_iter().flatten();
        needs.filter(|need| self.live(need))
    }
}

/// The scope: the seeds, everything under a member by `parent`, and every
/// live task a member needs, in any store.
fn scope(union: &Union, seeds: &Seeds) -> BTreeSet<String> {
    let labelled = |row: &Row| {
        let carries = |task: &Task| task.labels.iter().any(|l| seeds.labels.contains(l));
        row.task.is_some_and(carries)
    };
    let mut members: BTreeSet<String> = union
        .rows
        .iter()
        .filter(|&(gid, row)| seeds.roots.contains(gid) || labelled(row))
        .map(|(gid, _)| gid.clone())
        .collect();
    let mut stack: Vec<String> = members.iter().cloned().collect();
    while let Some(gid) = stack.pop() {
        let under = union.children.get(&gid).into_iter().flatten();
        for next in under.chain(union.live_needs(&gid)) {
            if members.insert(next.clone()) {
                stack.push(next.clone());
            }
        }
    }
    members
}

/// The seeds no task answers to.
fn missing(union: &Union, seeds: &Seeds) -> Seeds {
    let carried = |label: &String| {
        let carries = |task: &Task| task.labels.contains(label);
        union.rows.values().any(|row| row.task.is_some_and(carries))
    };
    let absent = |root: &&String| !union.rows.contains_key(*root);
    let uncarried = |label: &&String| !carried(label);
    Seeds {
        roots: seeds.roots.iter().filter(absent).cloned().collect(),
        labels: seeds.labels.iter().filter(uncarried).cloned().collect(),
    }
}

fn size(union: &Union, scope: &BTreeSet<String>) -> Vec<SizeRow> {
    let mut counts: BTreeMap<(&str, &str), i64> = BTreeMap::new();
    for gid in scope {
        let row = &union.rows[gid];
        *counts.entry((row.repo, row.status)).or_default() += 1;
    }
    counts
        .into_iter()
        .map(|((repo, status), n)| SizeRow {
            repo: repo.to_string(),
            status: status.to_string(),
            n,
        })
        .collect()
}

/// The day a done task closed: its latest transition to done with a
/// conforming stamp, `facts.done_at`.
fn closed_on(task: &Task) -> Option<String> {
    if task.status != Status::Done {
        return None;
    }
    let at = task
        .log
        .iter()
        .map(|line| parse_log_line(line))
        .filter(|entry| entry.to == Some(Status::Done))
        .filter_map(|entry| entry.date.as_deref().and_then(stamp_secs))
        .max()?;
    Some(stamp_of(at)[..10].to_string())
}

/// The stores an umbrella's open needs sit in, most needed first.
fn waits_on(union: &Union, umbrella: &str, kids: &[String]) -> Vec<(String, i64)> {
    let home = union.rows[umbrella].repo;
    let family = std::iter::once(umbrella).chain(kids.iter().map(String::as_str));
    let mut needed: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for member in family.filter(|member| union.live(member)) {
        for need in union.live_needs(member) {
            let store = union.rows[need].repo;
            if store != home {
                needed.entry(store).or_default().insert(need.as_str());
            }
        }
    }
    let mut out: Vec<(String, i64)> = needed
        .into_iter()
        .map(|(store, tasks)| (store.to_string(), count(tasks.len())))
        .collect();
    out.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    out
}

fn umbrellas(union: &Union, scope: &BTreeSet<String>) -> Vec<Umbrella> {
    let mut out: Vec<Umbrella> = scope
        .iter()
        .filter_map(|gid| {
            let kids = union.children.get(gid)?;
            let row = &union.rows[gid];
            let done = kids.iter().filter(|kid| union.rows[*kid].status == "done");
            Some(Umbrella {
                gid: gid.clone(),
                status: row.status.to_string(),
                done: count(done.count()),
                children: count(kids.len()),
                closed: row.task.and_then(closed_on),
                waits_on: waits_on(union, gid, kids),
                title: row.task.map(|t| t.title.clone()),
            })
        })
        .collect();
    out.sort_by_key(|u| (!is_live(&u.status), u.gid.clone()));
    out
}

/// The live members that need `blocker`, directly or through other live
/// members. A dependent outside the scope is another strand's.
fn waiting(union: &Union, scope: &BTreeSet<String>, blocker: &str) -> i64 {
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    let mut stack = vec![blocker];
    while let Some(gid) = stack.pop() {
        for dependent in union.dependents.get(gid).into_iter().flatten() {
            if scope.contains(dependent) && union.live(dependent) && seen.insert(dependent.as_str())
            {
                stack.push(dependent.as_str());
            }
        }
    }
    count(seen.len())
}

/// A ready task in its store's queue.
struct Slot<'a> {
    gid: &'a str,
    /// Its `seq`, or the floor the unranked share.
    place: i64,
    task: &'a Task,
}

fn blockers(stores: &[RepoStore], union: &Union, scope: &BTreeSet<String>) -> Vec<Blocker> {
    // Each store's queue: its ready tasks that are not asks, in its order
    // — place, then created with the undated last, then id.
    let graph = crate::graph::compute(stores, &[]);
    let mut queues: BTreeMap<&str, Vec<Slot>> = BTreeMap::new();
    for row in graph.iter().filter(|row| row.ready) {
        if let Some(task) = union.rows[&row.gid].task.filter(|t| t.to.is_none()) {
            let slot = Slot {
                gid: &row.gid,
                place: row.place,
                task,
            };
            queues.entry(row.repo.as_str()).or_default().push(slot);
        }
    }
    let mut out = Vec::new();
    for queue in queues.values_mut() {
        queue.sort_by_key(|slot| {
            let created = slot.task.created.as_deref();
            (slot.place, created.is_none(), created, &slot.task.id)
        });
        let length = count(queue.len());
        for (at, slot) in queue.iter().enumerate() {
            // None for a task outside the scope: a live task a member
            // needs is a member.
            let members = waiting(union, scope, slot.gid);
            if members > 0 {
                out.push(Blocker {
                    gid: slot.gid.to_string(),
                    waiting: members,
                    place: count(at + 1),
                    queued: length,
                    claimed_by: slot.task.claimed_by.clone(),
                    title: slot.task.title.clone(),
                });
            }
        }
    }
    out.sort_by(|a, b| b.waiting.cmp(&a.waiting).then_with(|| a.gid.cmp(&b.gid)));
    out
}

fn asks(stores: &[RepoStore], union: &Union, scope: &BTreeSet<String>) -> Vec<AskCount> {
    let answers = answers_of(stores);
    let mut counts: BTreeMap<&'static str, i64> = BTreeMap::new();
    for gid in scope.iter().filter(|gid| union.live(gid)) {
        if union.rows[gid].task.is_some_and(|t| t.to.is_some()) {
            let state = match answers.get(gid) {
                Some(answer) if answer.is_done() => "answered",
                Some(_) => "being answered",
                None => "unanswered",
            };
            *counts.entry(state).or_default() += 1;
        }
    }
    counts
        .into_iter()
        .map(|(state, n)| AskCount { state, n })
        .collect()
}

/// Read the strand these seeds reach over the loaded union.
#[must_use]
pub fn read(stores: &[RepoStore], seeds: &Seeds) -> Strand {
    let union = Union::of(stores);
    let scope = scope(&union, seeds);
    Strand {
        size: size(&union, &scope),
        umbrellas: umbrellas(&union, &scope),
        blockers: blockers(stores, &union, &scope),
        asks: asks(stores, &union, &scope),
        missing: missing(&union, seeds),
        scope,
    }
}
