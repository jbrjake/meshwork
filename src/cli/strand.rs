//! `portfolio strand`: the verb over `crate::strand`. It spells the seeds,
//! refuses one that names nothing, and prints the model's four tables — a
//! digest as text, whole as JSON. The rows and their numbers are the
//! model's; nothing here reads a store.

use super::query::LISTING_CAP;
use crate::registry::{Registry, SkippedRepo};
use crate::store::RepoStore;
use crate::strand::{Blocker, Seeds, Strand, Umbrella};
use crate::write::clamp_bytes;

/// A title's share of a text line, in bytes.
const TITLE_CLAMP: usize = 56;

#[derive(clap::Args)]
pub(crate) struct StrandArgs {
    /// A root task, <repo>#<id>: a seed, with everything under it.
    #[arg(value_name = "REPO#ID")]
    roots: Vec<String>,
    /// Every task carrying this label is a seed; repeat it for more.
    #[arg(long = "label", value_name = "LABEL")]
    labels: Vec<String>,
}

impl StrandArgs {
    /// The seeds as the union names them: a root under its repo's present
    /// name, and a bare id under the store whose alias is its prefix.
    ///
    /// # Errors
    /// No seed was given.
    pub(super) fn seeds(&self, reg: &Registry, stores: &[RepoStore]) -> Result<Seeds, String> {
        if self.roots.is_empty() && self.labels.is_empty() {
            return Err(
                "a strand is read from seeds — name a root task (`<repo>#<id>`), a label \
                 (`--label <l>`), or any number of each"
                    .to_string(),
            );
        }
        let named = |given: &String| {
            if given.contains('#') {
                return reg.canonical_ref(given).unwrap_or_else(|| given.clone());
            }
            let prefix = given.split('-').next().unwrap_or(given);
            let owner = stores.iter().find(|store| store.config.alias == prefix);
            owner.map_or_else(|| given.clone(), |store| store.gid(given))
        };
        let mut seeds = Seeds::default();
        for root in self.roots.iter().map(named) {
            if !seeds.roots.contains(&root) {
                seeds.roots.push(root);
            }
        }
        for label in &self.labels {
            if !seeds.labels.contains(label) {
                seeds.labels.push(label.clone());
            }
        }
        Ok(seeds)
    }
}

/// Refuse a read whose seeds did not all name something: its scope is what
/// the others reached, and nothing on the page would say so.
///
/// # Errors
/// A root no loaded store holds, or a label no task carries — each by name.
pub(super) fn refuse_missing(strand: &Strand, skipped: &[SkippedRepo]) -> Result<(), String> {
    if strand.missing.is_empty() {
        return Ok(());
    }
    let root = |gid: &String| {
        let repo = gid.split_once('#').map(|(repo, _)| repo);
        let unloaded = repo.and_then(|repo| skipped.iter().find(|skip| skip.repo == repo));
        match (repo, unloaded) {
            (None, _) => format!("no task {gid} (a root is a <repo>#<id>)"),
            (Some(repo), Some(skip)) => {
                format!("no task {gid} ({repo} is not loaded here: {})", skip.reason)
            }
            (Some(_), None) => format!("no task {gid}"),
        }
    };
    let label = |label: &String| format!("no task carries the label {label}");
    let missing = &strand.missing;
    let each: Vec<String> = missing
        .roots
        .iter()
        .map(root)
        .chain(missing.labels.iter().map(label))
        .collect();
    Err(format!(
        "portfolio strand: {} — nothing read: a strand short of a seed would read as the \
         whole one",
        each.join("; ")
    ))
}

fn plural(n: i64) -> &'static str {
    if n == 1 {
        ""
    } else {
        "s"
    }
}

fn count(n: usize) -> i64 {
    i64::try_from(n).unwrap_or(i64::MAX)
}

/// The first line: what the seeds were and what the scope came to.
fn headline(seeds: &Seeds, strand: &Strand) -> String {
    let mut named = seeds.roots.clone();
    named.extend(seeds.labels.iter().map(|label| format!("label {label}")));
    let (tasks, stores) = (strand.tasks(), count(strand.stores().len()));
    format!(
        "strand {} — {tasks} task{} in {stores} store{}, {} live",
        named.join(" · "),
        plural(tasks),
        plural(stores),
        strand.live()
    )
}

/// One line a store: its members by status, in the order the header names.
fn size_lines(strand: &Strand) -> Vec<String> {
    let stores = strand.stores();
    let width = stores.iter().map(|store| store.len()).max().unwrap_or(0);
    let mut out = vec!["by store (open doing blocked · done dropped):".to_string()];
    for store in stores {
        let n = |status: &str| {
            let rows = strand.size.iter();
            let row = rows.filter(|row| row.repo == store && row.status == status);
            row.map(|row| row.n).sum::<i64>()
        };
        // A root that names a file the parser refused is a member too.
        let invalid = match n("invalid") {
            0 => String::new(),
            files => format!(" · {files} invalid"),
        };
        out.push(format!(
            "  {store:width$}  {} {} {} · {} {}{invalid}",
            n("open"),
            n("doing"),
            n("blocked"),
            n("done"),
            n("dropped")
        ));
    }
    out
}

fn title(text: &str) -> String {
    clamp_bytes(text, TITLE_CLAMP)
}

fn umbrella_line(u: &Umbrella) -> String {
    let mut facts = vec![format!("{}/{}", u.done, u.children)];
    match (u.status.as_str(), &u.closed) {
        ("open", _) => {}
        ("done", Some(day)) => facts.push(format!("closed {day}")),
        (status, _) => facts.push(status.to_string()),
    }
    if !u.waits_on.is_empty() {
        let stores: Vec<String> = u.waits_on.iter().map(|(s, n)| format!("{s} {n}")).collect();
        facts.push(format!("waits on {}", stores.join(", ")));
    }
    // A file the parser refused has no title to show.
    let titled = u.title.as_deref().map(title).unwrap_or_default();
    format!("  {}  {}  {titled}", u.gid, facts.join(" · "))
        .trim_end()
        .to_string()
}

fn blocker_line(b: &Blocker) -> String {
    format!(
        "  {}  {} · {}/{} · {}  {}",
        b.gid,
        b.waiting,
        b.place,
        b.queued,
        b.claimed_by.as_deref().unwrap_or("unclaimed"),
        title(&b.title)
    )
}

/// A table's header and its first rows, with a line for the rest.
fn table<T>(name: &str, columns: &str, rows: &[T], line: fn(&T) -> String) -> Vec<String> {
    if rows.is_empty() {
        return vec![format!("{name}: none")];
    }
    let mut out = vec![format!("{name} ({}; {columns}):", rows.len())];
    out.extend(rows.iter().take(LISTING_CAP).map(line));
    if rows.len() > LISTING_CAP {
        let rest = rows.len() - LISTING_CAP;
        out.push(format!("  … and {rest} more (--json for the rest)"));
    }
    out
}

fn asks_line(strand: &Strand) -> String {
    let live: i64 = strand.asks.iter().map(|ask| ask.n).sum();
    if live == 0 {
        return "asks: none live".to_string();
    }
    let states: Vec<String> = strand
        .asks
        .iter()
        .map(|ask| format!("{} {}", ask.state, ask.n))
        .collect();
    format!("asks ({live} live): {}", states.join(" · "))
}

/// The read as text: the headline, then the four tables.
fn text(seeds: &Seeds, strand: &Strand) -> Vec<String> {
    let mut out = vec![headline(seeds, strand)];
    out.extend(size_lines(strand));
    out.extend(table(
        "umbrellas",
        "children done of all",
        &strand.umbrellas,
        umbrella_line,
    ));
    out.extend(table(
        "ready blockers",
        "waiting · place in its store's queue · claim",
        &strand.blockers,
        blocker_line,
    ));
    out.push(asks_line(strand));
    out
}

/// The read as JSON: every member and every row, nothing cut.
fn json_of(seeds: &Seeds, strand: &Strand, skipped: &serde_json::Value) -> serde_json::Value {
    let size: Vec<_> = strand
        .size
        .iter()
        .map(|r| serde_json::json!({ "repo": r.repo, "status": r.status, "n": r.n }))
        .collect();
    let umbrellas: Vec<_> = strand
        .umbrellas
        .iter()
        .map(|u| {
            let waits_on: Vec<_> = u
                .waits_on
                .iter()
                .map(|(repo, n)| serde_json::json!({ "repo": repo, "n": n }))
                .collect();
            serde_json::json!({ "gid": u.gid, "status": u.status, "done": u.done,
                "children": u.children, "closed": u.closed, "waits_on": waits_on,
                "title": u.title })
        })
        .collect();
    let blockers: Vec<_> = strand
        .blockers
        .iter()
        .map(|b| {
            serde_json::json!({ "gid": b.gid, "waiting": b.waiting, "place": b.place,
                "queued": b.queued, "claimed_by": b.claimed_by, "title": b.title })
        })
        .collect();
    let asks: Vec<_> = strand
        .asks
        .iter()
        .map(|a| serde_json::json!({ "state": a.state, "n": a.n }))
        .collect();
    serde_json::json!({
        "seeds": { "roots": seeds.roots, "labels": seeds.labels },
        "tasks": strand.tasks(), "stores": strand.stores().len(), "live": strand.live(),
        "members": strand.scope, "size": size, "umbrellas": umbrellas,
        "blockers": blockers, "asks": asks, "skipped": skipped,
    })
}

/// Print the read.
pub(super) fn emit(seeds: &Seeds, strand: &Strand, json: bool, skipped: &serde_json::Value) {
    if json {
        crate::cli::emit_json("portfolio strand", &json_of(seeds, strand, skipped));
    } else {
        for line in text(seeds, strand) {
            println!("{line}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{text, umbrella_line};
    use crate::strand::{Seeds, SizeRow, Strand, Umbrella};
    use std::collections::BTreeSet;

    fn umbrella(status: &str, closed: Option<&str>, title: Option<&str>) -> Umbrella {
        Umbrella {
            gid: "east#ea-umb0001".to_string(),
            status: status.to_string(),
            done: 1,
            children: 2,
            closed: closed.map(ToString::to_string),
            waits_on: Vec::new(),
            title: title.map(ToString::to_string),
        }
    }

    /// What the e2e's union has none of: an umbrella that is live and not
    /// open, one closed with no day in its log, one dropped, and a file the
    /// parser refused, which has no title.
    #[test]
    fn an_umbrella_says_its_state_unless_it_is_open() {
        let line = |status, closed, title| umbrella_line(&umbrella(status, closed, title));
        assert_eq!(line("open", None, Some("T")), "  east#ea-umb0001  1/2  T");
        assert_eq!(
            line("doing", None, Some("T")),
            "  east#ea-umb0001  1/2 · doing  T"
        );
        assert_eq!(
            line("blocked", None, Some("T")),
            "  east#ea-umb0001  1/2 · blocked  T"
        );
        assert_eq!(
            line("done", Some("2026-11-04"), Some("T")),
            "  east#ea-umb0001  1/2 · closed 2026-11-04  T"
        );
        assert_eq!(
            line("done", None, Some("T")),
            "  east#ea-umb0001  1/2 · done  T"
        );
        assert_eq!(
            line("dropped", None, Some("T")),
            "  east#ea-umb0001  1/2 · dropped  T"
        );
        assert_eq!(
            line("invalid", None, None),
            "  east#ea-umb0001  1/2 · invalid"
        );
    }

    /// One task in one store is not `1 tasks in 1 stores`; a member whose
    /// file did not parse is counted and named; and an empty table says so.
    #[test]
    fn a_strand_of_one_and_its_empty_tables() {
        let row = |status: &str, n| SizeRow {
            repo: "east".to_string(),
            status: status.to_string(),
            n,
        };
        let seeds = Seeds {
            roots: vec!["east#ea-one0001".to_string()],
            labels: Vec::new(),
        };
        let mut strand = Strand {
            scope: BTreeSet::from(["east#ea-one0001".to_string()]),
            size: vec![row("open", 1)],
            umbrellas: Vec::new(),
            blockers: Vec::new(),
            asks: Vec::new(),
            missing: Seeds::default(),
        };
        assert_eq!(
            text(&seeds, &strand),
            [
                "strand east#ea-one0001 — 1 task in 1 store, 1 live",
                "by store (open doing blocked · done dropped):",
                "  east  1 0 0 · 0 0",
                "umbrellas: none",
                "ready blockers: none",
                "asks: none live",
            ]
        );
        strand.size = vec![row("invalid", 1), row("open", 2)];
        let lines = text(&seeds, &strand);
        assert_eq!(
            lines[0],
            "strand east#ea-one0001 — 3 tasks in 1 store, 2 live"
        );
        assert_eq!(lines[2], "  east  2 0 0 · 0 0 · 1 invalid");
    }
}
