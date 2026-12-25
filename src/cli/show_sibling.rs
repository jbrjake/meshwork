//! Where `show` finds a task this repo's store does not hold: the
//! registered sibling that owns the id. Reading only — the sibling's
//! store is loaded through the registry and never written.

use crate::store::RepoStore;
use std::path::Path;

/// The registered store that owns `id`, and the id without its repo name.
/// `repo#id` names the store outright; a bare id belongs to the store
/// whose alias is its prefix. `None` without a registry, for a name or
/// prefix no loaded store owns, and for a bare id carrying this repo's own
/// alias — that one is simply missing here.
pub(super) fn owner_of(root: &Path, id: &str) -> Option<(RepoStore, String)> {
    let (repo_part, bare) = match id.split_once('#') {
        Some((repo, bare)) => (Some(repo), bare),
        None => (None, id),
    };
    let prefix = bare.split('-').next().unwrap_or(bare);
    let local_alias = crate::store::load_config(root).ok().map(|c| c.alias);
    if repo_part.is_none() && local_alias.as_deref() == Some(prefix) {
        return None;
    }
    let registry = crate::registry::quiet_load().ok()??;
    // The stores that load: a sibling this binary cannot read hides only
    // its own tasks.
    let (stores, _) = crate::registry::load_readable_stores(&registry);
    stores
        .into_iter()
        .find(|s| repo_part.map_or(s.config.alias == prefix, |repo| s.repo == repo))
        .map(|store| (store, bare.to_string()))
}

/// Whether `store` is the repo at `root`, however either path is spelled.
pub(super) fn is_here(store: &RepoStore, root: &Path) -> bool {
    match (
        std::fs::canonicalize(&store.root),
        std::fs::canonicalize(root),
    ) {
        (Ok(theirs), Ok(ours)) => theirs == ours,
        _ => store.root == root,
    }
}
