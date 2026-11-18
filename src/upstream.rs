//! The `upstream` view in Rust (FORMAT.md §Views), and the bookmark
//! `prime` keeps for it: what the other loaded repos closed inside the
//! window that no edge joins to a task of the looking repo, each row
//! saying whether that repo's live work waits on the one that closed it.
//! `prime` counts the waited-on rows since its last look, in a session
//! that never registers the views. The published SQL is the
//! specification; the differential test holds the two equal.
//!
//! The bookmark is one stamp in the per-clone `.cache/`, beside the
//! session ledger: where the last look ended. Losing it loses that one
//! boundary, and the window's own lower bound stands in.

use crate::parse::{ParsedTask, Status, Task};
use crate::store::RepoStore;
use crate::tables::qualify_ref;
use crate::views::{stamp_secs, Clock};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// One row of the view, for the looking repo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Closure {
    /// `repo#id` of the closed task.
    pub gid: String,
    /// The repo that closed it.
    pub up_repo: String,
    /// Its bare id.
    pub id: String,
    /// When it closed: epoch seconds, UTC.
    pub closed_at: i64,
    /// Live work in the looking repo waits on `up_repo`.
    pub waited_on: bool,
}

fn repo_of(gid: &str) -> &str {
    gid.split('#').next().unwrap_or(gid)
}

fn valid(store: &RepoStore) -> impl Iterator<Item = &Task> {
    store.entries.iter().filter_map(|e| match &e.parsed {
        ParsedTask::Valid(t) => Some(t.as_ref()),
        ParsedTask::Invalid(_) => None,
    })
}

/// Every edge a task declares, as the `edges` table carries it: the
/// qualified target of each `needs`, `parent`, `discovered-from`,
/// `relates` and `answers`.
fn targets(store: &RepoStore, t: &Task) -> Vec<String> {
    t.needs
        .iter()
        .chain(&t.parent)
        .chain(&t.discovered_from)
        .chain(&t.relates)
        .chain(&t.answers)
        .map(|target| qualify_ref(store, target))
        .collect()
}

/// The repos `me`'s live work waits on: the repo of a live task's
/// cross-repo `needs`, and the addressee of a live ask.
fn waited(stores: &[RepoStore], me: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for store in stores.iter().filter(|s| s.repo == me) {
        let live = valid(store)
            .filter(|t| matches!(t.status, Status::Open | Status::Doing | Status::Blocked));
        for t in live {
            for need in &t.needs {
                out.insert(repo_of(&qualify_ref(store, need)).to_string());
            }
            if let Some(to) = &t.to {
                out.insert(repo_of(to).to_string());
            }
        }
    }
    out.remove(me);
    out
}

/// The gids an edge of any kind joins to a task of `me`, either way.
fn linked(stores: &[RepoStore], me: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for store in stores {
        for t in valid(store) {
            for dst in targets(store, t) {
                if repo_of(&dst) == me {
                    out.insert(store.gid(&t.id));
                }
                if store.repo == me {
                    out.insert(dst);
                }
            }
        }
    }
    out
}

/// When a done task closed: its latest transition into a terminal status
/// with a conforming stamp — `facts.terminal_at`.
fn closed_at(t: &Task) -> Option<i64> {
    t.log
        .iter()
        .map(|line| crate::parse::parse_log_line(line))
        .filter(|e| matches!(e.to, Some(Status::Done | Status::Dropped)))
        .filter_map(|e| e.date.as_deref().and_then(stamp_secs))
        .max()
}

/// The view's rows for `me` over the loaded stores, by gid: every task
/// another store closed inside the clock's window that no edge joins to a
/// task of `me`. Empty when `me` is not among the stores, and so for any
/// single-repo load.
#[must_use]
pub fn closures(stores: &[RepoStore], clock: &Clock, me: &str) -> Vec<Closure> {
    if !stores.iter().any(|s| s.repo == me) {
        return Vec::new();
    }
    let since = clock.now_secs - clock.window_days * 86_400;
    let waited = waited(stores, me);
    let linked = linked(stores, me);
    let mut out = Vec::new();
    for store in stores.iter().filter(|s| s.repo != me) {
        for t in valid(store).filter(|t| t.status == Status::Done) {
            let gid = store.gid(&t.id);
            let Some(at) = closed_at(t).filter(|at| *at >= since) else {
                continue;
            };
            if linked.contains(&gid) {
                continue;
            }
            out.push(Closure {
                gid,
                up_repo: store.repo.clone(),
                id: t.id.clone(),
                closed_at: at,
                waited_on: waited.contains(&store.repo),
            });
        }
    }
    out.sort_by(|a, b| a.gid.cmp(&b.gid));
    out
}

/// What one look reports: the waited-on closures since the look before.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Look {
    /// Where the window starts: epoch seconds, UTC.
    pub since: i64,
    /// The start came from the bookmark; otherwise it is the stats
    /// window's lower bound.
    pub bookmarked: bool,
    /// Closures counted.
    pub closed: usize,
    /// The count by closing repo, largest first, then by name.
    pub repos: Vec<(String, usize)>,
}

/// Where a look's window starts: the bookmark when it names an instant
/// inside the stats window and not after now, else the window's lower
/// bound — so a look never counts a row the view does not hold.
#[must_use]
pub fn window_start(bookmark: Option<&str>, clock: &Clock) -> (i64, bool) {
    let floor = clock.now_secs - clock.window_days * 86_400;
    match bookmark.map(str::trim).and_then(stamp_secs) {
        Some(at) if at >= floor && at <= clock.now_secs => (at, true),
        _ => (floor, false),
    }
}

/// The look from `me` at `clock`, given the bookmark as last written.
#[must_use]
pub fn look(stores: &[RepoStore], clock: &Clock, me: &str, bookmark: Option<&str>) -> Look {
    let (since, bookmarked) = window_start(bookmark, clock);
    let mut by_repo: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
    for c in closures(stores, clock, me) {
        if c.waited_on && c.closed_at >= since {
            *by_repo.entry(c.up_repo).or_default() += 1;
        }
    }
    let mut repos: Vec<(String, usize)> = by_repo.into_iter().collect();
    repos.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    Look {
        since,
        bookmarked,
        closed: repos.iter().map(|(_, n)| n).sum(),
        repos,
    }
}

/// The bookmark's file: per clone, gitignored, safe to delete.
#[must_use]
pub fn seen_path(root: &Path) -> PathBuf {
    root.join("docs")
        .join("meshwork")
        .join(".cache")
        .join("upstream-seen")
}

/// The bookmark as last written, when there is one to read.
#[must_use]
pub fn read_seen(root: &Path) -> Option<String> {
    std::fs::read_to_string(seen_path(root)).ok()
}

/// Move the bookmark to `stamp`: the look that just ended.
///
/// # Errors
/// Filesystem failures creating `.cache/` or writing the stamp.
pub fn write_seen(root: &Path, stamp: &str) -> std::io::Result<()> {
    let path = seen_path(root);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, format!("{stamp}\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: &str = "2026-08-10T12:00Z";

    fn clock() -> Clock {
        Clock {
            now_secs: stamp_secs(NOW).unwrap(),
            source: "override",
            window_days: 7,
        }
    }

    #[test]
    fn the_bookmark_starts_the_window_only_when_it_can() {
        let c = clock();
        let floor = stamp_secs("2026-08-03T12:00Z").unwrap();
        let at = |s: &str| stamp_secs(s).unwrap();
        assert_eq!(window_start(None, &c), (floor, false));
        assert_eq!(
            window_start(Some("2026-08-09T08:30Z\n"), &c),
            (at("2026-08-09T08:30Z"), true)
        );
        assert_eq!(
            window_start(Some("2026-08-09"), &c),
            (at("2026-08-09"), true)
        );
        assert_eq!(window_start(Some(NOW), &c), (c.now_secs, true));
        assert_eq!(window_start(Some("2026-08-03T12:00Z"), &c), (floor, true));
        for unusable in ["", "last tuesday", "2026-08-03T11:59Z", "2026-08-10T12:01Z"] {
            assert_eq!(
                window_start(Some(unusable), &c),
                (floor, false),
                "{unusable}"
            );
        }
    }
}
