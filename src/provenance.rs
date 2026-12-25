//! Ride-along provenance guard (mw-egksvhm; DESIGN §12b gate routing,
//! director ruling 2026-08-14). Confirmed threat: one PR carries a task
//! plus the test its `run` verify names — merged, the task self-verifies
//! against attacker code at close. Judgment is a union, conservative in
//! both directions: every commit touching the task file is judged by its
//! OWN full delta — a squash-merge is the whole PR in one linear commit,
//! so single-commit task+code combos always gate — and a commit that
//! reached mainline through a merge is ADDITIONALLY judged by that
//! merge's entire first-parent delta, so a PR splitting task and test
//! across inner commits is still one arrival. The merge basis widens
//! the net to the delivered group; it never exempts a commit. No merge
//! style is forced on contributors. Local refs only, zero network
//! (MW-J6); when git cannot answer, degrade toward gating, never trust.
//!
//! The same question is asked of the clone's own state: [`clone_own`]
//! says whether a file under `.cache/` came by a commit.

use std::collections::HashSet;
use std::path::Path;
use std::process::Command;

/// The store prefix that makes a merge delta harmless. It is harmless
/// because nothing under it is built: [`in_store`] is what a `run` is held
/// to before it names a manifest.
pub const STORE_PREFIX: &str = "docs/meshwork/";

/// Is `path` the store or inside it, as the filesystem resolves both? A
/// `run` whose manifest is there would build what a store-only arrival
/// carried, with nothing for the guard to gate. Asked of directory
/// entries, as [`clone_own`] asks: another spelling of the store's path,
/// or a link that leads into it, is still the store. A path that is not
/// there builds nothing and is not inside.
#[must_use]
pub fn in_store(root: &Path, path: &Path) -> bool {
    let entry_of = |path: &Path| std::fs::canonicalize(path).ok();
    let Some(store) = entry_of(&root.join(STORE_PREFIX)).and_then(|real| entry(&real)) else {
        return false;
    };
    entry_of(path).is_some_and(|real| {
        real.ancestors()
            .any(|dir| entry(dir).as_ref() == Some(&store))
    })
}

/// The refusal of a `manifest=` that is [`in_store`], or names it as text.
#[must_use]
pub fn manifest_in_store(manifest: &str) -> String {
    format!(
        "manifest= names a crate outside the store: {manifest:?} is inside {STORE_PREFIX}, \
         which carries tasks, and a task never builds what came with it"
    )
}

/// Verdict on one task file's arrival history.
#[derive(Debug)]
pub enum Provenance {
    /// Operator-authored commits and store-only merges — `run` verifies
    /// on this task may execute approval-free.
    Trusted,
    /// A commit or merge delivered this task alongside non-store
    /// content; every `run` on the task gates like legacy shell.
    RodeAlong {
        /// The arrival judged mixed: the commit itself, or its landing
        /// merge (full hash).
        arrival: String,
        /// One offending path outside the store, for the refusal line.
        path: String,
    },
    /// Git could not answer; callers gate — never degrade toward trust.
    Unknown {
        /// What failed.
        why: String,
    },
}

/// Judge the merges that delivered `rel` (a repo-relative task file).
#[must_use]
pub fn task_provenance(root: &Path, rel: &str) -> Provenance {
    match compute(root, rel) {
        Ok(p) => p,
        Err(why) => Provenance::Unknown { why },
    }
}

fn compute(root: &Path, rel: &str) -> Result<Provenance, String> {
    let touching = git_lines(root, &["log", "--follow", "--format=%H", "--", rel])?;
    if touching.is_empty() {
        // Never committed: authored in this clone — the operator's own.
        return Ok(Provenance::Trusted);
    }
    let mainline: HashSet<String> = git_lines(root, &["rev-list", "--first-parent", "HEAD"])?
        .into_iter()
        .collect();
    // Oldest→newest so the FIRST match below is the landing merge.
    let merges = git_lines(
        root,
        &[
            "rev-list",
            "--first-parent",
            "--merges",
            "--reverse",
            "HEAD",
        ],
    )?;
    for commit in &touching {
        // The commit's own full delta — catches squash-merges and every
        // other single-commit task+code combo.
        if let Some(path) = commit_offender(root, commit)? {
            return Ok(Provenance::RodeAlong {
                arrival: commit.clone(),
                path,
            });
        }
        // Merge-landed commits: additionally judge the whole delivered
        // group, so task and test split across a PR's inner commits are
        // still seen as one arrival.
        if !mainline.contains(commit) {
            let landing = landing_merge(root, commit, &merges)?;
            if let Some(path) = merge_offender(root, &landing)? {
                return Ok(Provenance::RodeAlong {
                    arrival: landing,
                    path,
                });
            }
        }
    }
    Ok(Provenance::Trusted)
}

/// First non-store path in one commit's own delta. Merge commits judge
/// their whole first-parent delta; root commits diff against empty.
fn commit_offender(root: &Path, commit: &str) -> Result<Option<String>, String> {
    if is_merge(root, commit)? {
        return merge_offender(root, commit);
    }
    let delta = git_lines(
        root,
        &[
            "diff-tree",
            "--no-commit-id",
            "--name-only",
            "-r",
            "--root",
            commit,
        ],
    )?;
    Ok(delta.into_iter().find(|p| !p.starts_with(STORE_PREFIX)))
}

/// The first-parent merge that brought `commit` to mainline: the oldest
/// merge containing it whose mainline parent does not.
fn landing_merge(root: &Path, commit: &str, merges: &[String]) -> Result<String, String> {
    for m in merges {
        if is_ancestor(root, commit, m)? && !is_ancestor(root, commit, &format!("{m}^1"))? {
            return Ok(m.clone());
        }
    }
    Err(format!("no landing merge found for {commit}"))
}

/// First path in a merge's whole first-parent delta that falls outside
/// the store — the ride-along payload, if any.
fn merge_offender(root: &Path, merge: &str) -> Result<Option<String>, String> {
    let delta = git_lines(root, &["diff", "--name-only", &format!("{merge}^1"), merge])?;
    Ok(delta.into_iter().find(|p| !p.starts_with(STORE_PREFIX)))
}

/// Is the file at `rel`, a path under the gitignored `.cache/`, this
/// clone's own? Per-clone state is trusted because no merge delivers it,
/// and the ignore that keeps it out stops `git add`, never `git add -f`:
/// a tracked file is checked out by a merge whatever the ignore says. So
/// the file is the clone's own only while git tracks nothing that is the
/// file or a step on the way to it from the root.
///
/// The question is put to the filesystem, never to a name. A filesystem
/// that folds case opens `RUNNERS.TOML` and `me\u{17f}hwork/` as the
/// names the binary reads, and git holds each as a path of its own; a
/// tracked link or submodule may stand where a directory is expected.
/// Every tracked path is therefore resolved to its directory entry and
/// held against the entries of the route. A file that is not there has
/// nothing to refuse, and no process is spawned for it.
///
/// # Errors
/// Why the file is not read: git tracks a path on the route, named as git
/// spells it with the `git rm` that removes it; or git could not say.
pub fn clone_own(root: &Path, rel: &str) -> Result<(), String> {
    if std::fs::symlink_metadata(root.join(rel)).is_err() {
        return Ok(());
    }
    let route = route(root, rel);
    let unsaid = |why: String| format!("git could not say whether it is tracked ({why})");
    let out = Command::new("git")
        .args(["ls-files", "-z", "--", ":(top)"])
        .current_dir(root)
        .output()
        .map_err(|e| unsaid(format!("git ls-files: {e}")))?;
    if !out.status.success() {
        return Err(unsaid(
            String::from_utf8_lossy(&out.stderr).trim().to_string(),
        ));
    }
    let tracked = out
        .stdout
        .split(|b| *b == 0)
        .filter(|path| !path.is_empty())
        .find(|path| entry(&root.join(tracked_path(path))).is_some_and(|e| route.contains(&e)));
    match tracked {
        None => Ok(()),
        Some(path) => {
            let named: String = String::from_utf8_lossy(path).escape_default().collect();
            let what = if named == rel {
                "it".to_string()
            } else {
                format!("{named}, which is the file or a step on the way to it")
            };
            Err(format!(
                "git tracks {what}, so it came by a commit and is not this clone's own \
                 \u{2014} `git rm {named}` removes it"
            ))
        }
    }
}

/// The directory entries that lead from `root` to the file at `rel`: each
/// step of the path, and the file that a link among them ends at.
fn route(root: &Path, rel: &str) -> Vec<Entry> {
    let mut held = Vec::new();
    let mut at = root.to_path_buf();
    for step in rel.split('/') {
        at.push(step);
        held.extend(entry(&at));
    }
    held.extend(
        std::fs::canonicalize(&at)
            .ok()
            .and_then(|real| entry(&real)),
    );
    held
}

/// One directory entry, as the filesystem tells two apart: the device and
/// inode of what the path names, a link counted as itself.
#[cfg(unix)]
type Entry = (u64, u64);

#[cfg(unix)]
fn entry(path: &Path) -> Option<Entry> {
    use std::os::unix::fs::MetadataExt;
    std::fs::symlink_metadata(path)
        .ok()
        .map(|m| (m.dev(), m.ino()))
}

/// A path as `git ls-files -z` printed it: bytes, which are the name.
#[cfg(unix)]
fn tracked_path(bytes: &[u8]) -> std::path::PathBuf {
    use std::os::unix::ffi::OsStrExt;
    std::ffi::OsStr::from_bytes(bytes).into()
}

/// One directory entry where the system gives no device and inode: the
/// open file, which a link is followed to. A tracked link that ends on
/// the route is then read as a step of it.
#[cfg(not(unix))]
type Entry = same_file::Handle;

#[cfg(not(unix))]
fn entry(path: &Path) -> Option<Entry> {
    same_file::Handle::from_path(path).ok()
}

#[cfg(not(unix))]
fn tracked_path(bytes: &[u8]) -> std::path::PathBuf {
    String::from_utf8_lossy(bytes).into_owned().into()
}

fn is_merge(root: &Path, commit: &str) -> Result<bool, String> {
    let line = git_lines(root, &["rev-list", "--parents", "-n", "1", commit])?;
    Ok(line
        .first()
        .is_some_and(|l| l.split_whitespace().count() > 2))
}

fn is_ancestor(root: &Path, a: &str, b: &str) -> Result<bool, String> {
    let status = Command::new("git")
        .args(["merge-base", "--is-ancestor", a, b])
        .current_dir(root)
        .status()
        .map_err(|e| format!("git merge-base: {e}"))?;
    match status.code() {
        Some(0) => Ok(true),
        Some(1) => Ok(false),
        other => Err(format!("git merge-base --is-ancestor {a} {b}: {other:?}")),
    }
}

fn git_lines(root: &Path, args: &[&str]) -> Result<Vec<String>, String> {
    let out = Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .map_err(|e| format!("git {}: {e}", args.join(" ")))?;
    if !out.status.success() {
        return Err(format!(
            "git {}: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(str::to_string)
        .collect())
}
