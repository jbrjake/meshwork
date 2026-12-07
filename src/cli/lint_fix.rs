//! `lint --fix`: the mechanical repairs — union-merge duplicate keys,
//! post-merge duplicate IDs (MW-A4/I2), misplaced terminal files, lost
//! union attributes, body prose stranded in the tail sections — each
//! logged in the file it touches. Under a scope the pass writes only the
//! task files the scope holds and names what it passed over; a repair
//! that is the whole store's (the attributes file, the shim, duplicate
//! ids, archive bundling) is never a scoped pass's to make.

use super::lint_scope::Scope;
use crate::archive::Located;
use crate::edit::{append_section_entry, set_scalar};
use crate::parse::{ParsedTask, Status};
use crate::store::RepoStore;

/// One `--fix` pass: what it may write, how much it wrote, and what it
/// would have mended outside its scope.
struct Pass<'a> {
    scope: &'a Scope,
    fixed: usize,
    left: Vec<String>,
}

impl Pass<'_> {
    /// Whether this task's repair is the pass's to write. One outside the
    /// scope is noted as left, once however many repairs it wanted.
    fn takes(&mut self, id: &str) -> bool {
        if self.scope.holds(id) {
            self.fixed += 1;
            return true;
        }
        self.leave(id.to_string());
        false
    }

    fn leave(&mut self, what: String) {
        if !self.left.contains(&what) {
            self.left.push(what);
        }
    }

    fn whole_store(&self) -> bool {
        self.scope.tasks().is_none()
    }
}

/// Run the repairs `scope` allows over the pre-fix snapshot, saying what
/// was done. Returns what a scoped pass left for a whole-store one.
pub(super) fn run(store: &RepoStore, scope: &Scope, json: bool) -> Result<Vec<String>, String> {
    let mut pass = Pass {
        scope,
        fixed: 0,
        left: Vec::new(),
    };
    fix_duplicate_keys(store, &mut pass)?;
    fix_needs_collision(store, &mut pass)?;
    fix_stranded_block(store, &mut pass)?;
    fix_duplicate_ids(store, &mut pass)?;
    fix_misplaced(store, &mut pass)?;
    fix_gitattributes(store, &mut pass)?;
    fix_stray_tail(store, &mut pass)?;
    fix_crossrepo_docs(store, &mut pass)?;
    fix_shim(store, &mut pass, json)?;
    if pass.fixed > 0 && !json {
        println!("fixed {} file(s)", pass.fixed);
    }
    fix_compact(store, &mut pass, json)?;
    if !pass.left.is_empty() && !json {
        println!("{}", left_line(&pass.left));
    }
    Ok(pass.left)
}

/// What a scoped pass left alone, on one line: the first few by name, the
/// rest counted — the line must not become the report it is scoped out of.
fn left_line(left: &[String]) -> String {
    const NAMED: usize = 8;
    let mut named: Vec<String> = left
        .iter()
        .take(NAMED)
        .map(|what| crate::cli::sanitize(what))
        .collect();
    if left.len() > NAMED {
        named.push(format!("and {} more", left.len() - NAMED));
    }
    format!(
        "left unrepaired elsewhere \u{2014} `lint --fix` mends them: {}",
        named.join(", ")
    )
}

/// Relocate parser-ignored tail content above the tail sections
/// (mw-t01ek6s/mw-n3xgfs0) on live tasks — the `cat >>` damage class.
/// Pure reorder plus one log entry recording the repair (MW-I1: repairs
/// are logged in the file they touched).
fn fix_stray_tail(store: &RepoStore, pass: &mut Pass) -> Result<(), String> {
    let today = crate::clock::stamp();
    for entry in &store.entries {
        let ParsedTask::Valid(t) = &entry.parsed else {
            continue;
        };
        if matches!(t.status, Status::Done | Status::Dropped) {
            continue;
        }
        let located = Located::for_entry(
            &crate::store::tasks_dir(&store.root),
            &entry.file_name,
            &t.id,
        );
        // Earlier repairs (re-slug, relocation) may have moved this entry
        // out from under the pre-fix snapshot — the reload settles it.
        let Ok(text) = located.read() else {
            continue;
        };
        let Some((repaired, moved)) = crate::lint_tail::relocate_stray(&text) else {
            continue;
        };
        if !pass.takes(&t.id) {
            continue;
        }
        let s = if moved == 1 { "" } else { "s" };
        let repaired = append_section_entry(
            &repaired,
            "log",
            &format!(
                "{today} lint --fix: relocated {moved} stray line{s} from the \
                 tail sections into the body"
            ),
        );
        located.write(&repaired)?;
    }
    Ok(())
}

/// Restore the union attribute lines lint errors on (mw-mtn4hp8): append
/// exactly the missing canonical lines, preserving whatever else the file
/// carries; create it when absent.
fn fix_gitattributes(store: &RepoStore, pass: &mut Pass) -> Result<(), String> {
    let missing = crate::lint::missing_union_lines(&store.root);
    if missing.is_empty() {
        return Ok(());
    }
    if !pass.whole_store() {
        pass.leave("docs/meshwork/.gitattributes".to_string());
        return Ok(());
    }
    let path = store
        .root
        .join("docs")
        .join("meshwork")
        .join(".gitattributes");
    let mut text = std::fs::read_to_string(&path).unwrap_or_default();
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    for line in missing {
        text.push_str(line);
        text.push('\n');
    }
    std::fs::write(&path, text).map_err(|e| e.to_string())?;
    pass.fixed += 1;
    Ok(())
}

/// The committed shim, canonical and executable again (mw-26j4tq5) — the
/// repair the plugin's session-start hook makes when it runs, here for the
/// session whose hook could not. Says what it did: the file is not a task,
/// so no log line records the repair, and it wants a commit.
fn fix_shim(store: &RepoStore, pass: &mut Pass, json: bool) -> Result<(), String> {
    if !pass.whole_store() {
        if crate::lint_shim::drift(&store.root).is_some() {
            pass.leave(crate::lint_shim::SHIM.to_string());
        }
        return Ok(());
    }
    let Some(what) = crate::lint_shim::repair(&store.root)? else {
        return Ok(());
    };
    if !json {
        println!("{}: {what} \u{2014} commit it", crate::lint_shim::SHIM);
    }
    pass.fixed += 1;
    Ok(())
}

/// Move terminal tasks into `archive/` and live ones back out
/// (mw-45e2qf4) — the `misplaced` warning's mechanical repair.
fn fix_misplaced(store: &RepoStore, pass: &mut Pass) -> Result<(), String> {
    let tasks_dir = crate::store::tasks_dir(&store.root);
    for entry in &store.entries {
        let ParsedTask::Valid(t) = &entry.parsed else {
            continue;
        };
        let terminal = matches!(t.status, Status::Done | Status::Dropped);
        let in_archive = entry.file_name.starts_with("archive/");
        if terminal == in_archive || !pass.takes(&t.id) {
            continue;
        }
        // A live task inside a bundle comes out as its own file first
        // (mw-bvxpeef), then moves like any misplaced single.
        let path = if crate::archive::is_bundle_path(&entry.file_name) {
            crate::archive::extract(&tasks_dir, &t.id)?
        } else {
            tasks_dir.join(&entry.file_name)
        };
        crate::store::refuse_occupied(&path, terminal, &t.id)?;
        crate::store::relocate_for_status(&path, terminal).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Past the loose-file threshold, fold archived singles into bundles
/// (mw-bvxpeef) and say what happened; below it the archive is left
/// alone, so a routine fix run never bumps a store's format by surprise.
fn fix_compact(store: &RepoStore, pass: &mut Pass, json: bool) -> Result<(), String> {
    let tasks_dir = crate::store::tasks_dir(&store.root);
    let loose = crate::archive::loose_singles(&tasks_dir.join(crate::store::ARCHIVE_SUBDIR));
    if loose.len() < crate::archive::LOOSE_THRESHOLD {
        return Ok(());
    }
    if !pass.whole_store() {
        pass.leave(format!("the archive ({} loose files)", loose.len()));
        return Ok(());
    }
    let report = crate::archive::compact(&tasks_dir)?;
    if json {
        return Ok(());
    }
    if report.bundled > 0 {
        println!(
            "compacted {} archived file(s) into {} — the store is format 2 now",
            report.bundled,
            report.bundles.join(", ")
        );
    }
    for (name, why) in &report.skipped {
        println!(
            "left loose {}: {}",
            crate::cli::sanitize(name),
            crate::cli::sanitize(why)
        );
    }
    Ok(())
}

/// Union merge's signature damage: the same top-level key twice. Keep the
/// first value, drop the rest, log the repair in the task (MW-I1/I2) —
/// except a duplicated `status:`, whose true value is derived by
/// replaying the `## log` (mw-efmgn6b); position falls back only when the
/// log carries no transitions.
fn fix_duplicate_keys(store: &RepoStore, pass: &mut Pass) -> Result<(), String> {
    let today = crate::clock::stamp();
    for entry in &store.entries {
        let ParsedTask::Invalid(inv) = &entry.parsed else {
            continue;
        };
        if !inv.error.contains("duplicate frontmatter key") {
            continue;
        }
        let located = Located::for_entry(
            &crate::store::tasks_dir(&store.root),
            &entry.file_name,
            &inv.id,
        );
        let text = located.read()?;
        let Some((repaired, dropped)) = drop_duplicate_keys(&text) else {
            continue;
        };
        if !pass.takes(&inv.id) {
            continue;
        }
        let mut repaired = repaired;
        // A duplicated `status:` is never resolved by line order — either
        // side may land first, and picking it silently loses the other
        // side's transition. The log has the answer: replay it.
        let mut derived = false;
        if dropped.iter().any(|l| l.starts_with("status:")) {
            if let Some(truth) = status_from_log(&repaired) {
                repaired = set_scalar(&repaired, "status", Some(truth.as_str()))?;
                repaired = append_section_entry(
                    &repaired,
                    "log",
                    &format!(
                        "{today} lint --fix: status resolved to {} from the log tail (union merge duplicate)",
                        truth.as_str()
                    ),
                );
                derived = true;
            }
        }
        for line in &dropped {
            if derived && line.starts_with("status:") {
                continue; // covered by the derivation entry above
            }
            repaired = append_section_entry(
                &repaired,
                "log",
                &format!("{today} lint --fix: dropped duplicate `{line}` (union merge; kept the first value)"),
            );
        }
        located.write(&repaired)?;
    }
    Ok(())
}

/// Remove second-and-later occurrences of top-level keys in the
/// frontmatter; returns the repaired text and the dropped lines.
fn drop_duplicate_keys(text: &str) -> Option<(String, Vec<String>)> {
    let rest = text.strip_prefix("---\n")?;
    let end = rest.find("\n---")?;
    let (fm, tail) = (&rest[..end], &rest[end..]);

    let mut seen = Vec::new();
    let mut kept = Vec::new();
    let mut dropped = Vec::new();
    for line in fm.lines() {
        let key = line
            .chars()
            .next()
            .filter(char::is_ascii_alphabetic)
            .and_then(|_| line.split(':').next())
            .map(ToString::to_string);
        match key {
            Some(k) if seen.contains(&k) => dropped.push(line.to_string()),
            Some(k) => {
                seen.push(k);
                kept.push(line);
            }
            None => kept.push(line),
        }
    }
    if dropped.is_empty() {
        return None;
    }
    Some((format!("---\n{}{tail}", kept.join("\n")), dropped))
}

/// Pre-fix `dep add` damage (mw-csdzc20): a flow-style `needs: [...]`
/// line with the old block items stranded beneath it — invalid YAML the
/// verb reported as success. The flow line carries the union, so the
/// stray items drop only when every one already appears in the flow list;
/// any other shape is not mechanical and stays for a human.
fn fix_needs_collision(store: &RepoStore, pass: &mut Pass) -> Result<(), String> {
    let today = crate::clock::stamp();
    for entry in &store.entries {
        let ParsedTask::Invalid(inv) = &entry.parsed else {
            continue;
        };
        let located = Located::for_entry(
            &crate::store::tasks_dir(&store.root),
            &entry.file_name,
            &inv.id,
        );
        let Ok(text) = located.read() else {
            continue;
        };
        let Some((repaired, dropped)) = drop_needs_collision(&text) else {
            continue;
        };
        if !pass.takes(&inv.id) {
            continue;
        }
        let s = if dropped == 1 { "" } else { "s" };
        let repaired = append_section_entry(
            &repaired,
            "log",
            &format!(
                "{today} lint --fix: dropped {dropped} stranded needs item{s} \
                 already carried by the flow list"
            ),
        );
        located.write(&repaired)?;
    }
    Ok(())
}

/// A `docs:` item spelled `../<dir>/rest` — refused as `path-escape` —
/// becomes `<repo>#rest` when the registry resolves `<dir>` (mw-8q0srvb).
/// Surgical: the one list line changes, the rest of the file is bytes as
/// written; the repair is logged. No registry, no rewrite.
fn fix_crossrepo_docs(store: &RepoStore, pass: &mut Pass) -> Result<(), String> {
    let today = crate::clock::stamp();
    for entry in &store.entries {
        let ParsedTask::Valid(t) = &entry.parsed else {
            continue;
        };
        let rewrites: Vec<(String, String)> = t
            .docs
            .iter()
            .filter_map(|d| crate::docs::crossrepo_rewrite(d).map(|n| (d.clone(), n)))
            .collect();
        if rewrites.is_empty() || !pass.takes(&t.id) {
            continue;
        }
        let located = Located::for_entry(
            &crate::store::tasks_dir(&store.root),
            &entry.file_name,
            &t.id,
        );
        let mut text = located.read()?;
        for (old, new) in &rewrites {
            text = text.replacen(&format!("- {old}"), &format!("- {new}"), 1);
            text = append_section_entry(
                &text,
                "log",
                &format!("{today} lint --fix: docs: {old} \u{2192} {new} (registered repo)"),
            );
        }
        located.write(&text)?;
    }
    Ok(())
}

/// Indented lines stranded under a scalar key after a blank line — what a
/// block strip that stopped at the blank left behind. Mechanical by
/// shape (`edit::strip_stranded_block`), so it is dropped and logged.
fn fix_stranded_block(store: &RepoStore, pass: &mut Pass) -> Result<(), String> {
    let today = crate::clock::stamp();
    for entry in &store.entries {
        let ParsedTask::Invalid(inv) = &entry.parsed else {
            continue;
        };
        let located = Located::for_entry(
            &crate::store::tasks_dir(&store.root),
            &entry.file_name,
            &inv.id,
        );
        let Ok(text) = located.read() else {
            continue;
        };
        let Some((repaired, dropped)) = crate::edit::strip_stranded_block(&text) else {
            continue;
        };
        if !pass.takes(&inv.id) {
            continue;
        }
        let s = if dropped == 1 { "" } else { "s" };
        let repaired = append_section_entry(
            &repaired,
            "log",
            &format!(
                "{today} lint --fix: dropped {dropped} stranded line{s} left in the \
                 frontmatter under no key"
            ),
        );
        located.write(&repaired)?;
    }
    Ok(())
}

/// The collision signature, or None: a flow `needs: [...]` frontmatter
/// line directly followed by indented `- item` lines whose items are all
/// members of the flow list. Returns the text without the stray lines and
/// how many were dropped.
fn drop_needs_collision(text: &str) -> Option<(String, usize)> {
    let rest = text.strip_prefix("---\n")?;
    let end = rest.find("\n---")?;
    let (fm, tail) = (&rest[..end], &rest[end..]);

    let fm_lines: Vec<&str> = fm.lines().collect();
    let at = fm_lines
        .iter()
        .position(|l| l.starts_with("needs: [") && l.trim_end().ends_with(']'))?;
    let flow = fm_lines[at]
        .trim_end()
        .strip_prefix("needs: [")?
        .strip_suffix(']')?;
    let unquote = |s: &str| s.trim().trim_matches('"').to_string();
    let members: Vec<String> = flow.split(',').map(unquote).collect();

    let mut strays = 0;
    for line in &fm_lines[at + 1..] {
        let Some(item) = line
            .strip_prefix(' ')
            .map(str::trim_start)
            .and_then(|l| l.strip_prefix("- "))
        else {
            break;
        };
        if !members.contains(&unquote(item)) {
            return None; // an item the flow list never absorbed — not ours
        }
        strays += 1;
    }
    if strays == 0 {
        return None;
    }
    let mut kept: Vec<&str> = fm_lines[..=at].to_vec();
    kept.extend(&fm_lines[at + 1 + strays..]);
    Some((format!("---\n{}{tail}", kept.join("\n")), strays))
}

/// The true status after union damage (mw-efmgn6b): replay the `## log`,
/// latest transition wins — date order, later file position on ties, so
/// interleaved same-minute merges still resolve deterministically. `None`
/// when the log carries no transition entries.
fn status_from_log(text: &str) -> Option<Status> {
    let mut in_log = false;
    let mut best: Option<(String, Status)> = None;
    let lines: Vec<&str> = text.lines().collect();
    let fenced = crate::parse::fenced_lines(&lines);
    for (i, line) in lines.iter().enumerate() {
        if fenced[i] {
            continue; // quoted grammar is prose, not a heading or entry
        }
        let trimmed = line.trim_end();
        if trimmed == "## log" {
            in_log = true;
            continue;
        }
        if trimmed.starts_with("## ") {
            in_log = false;
            continue;
        }
        let Some(entry) = trimmed.strip_prefix("- ").filter(|_| in_log) else {
            continue;
        };
        let parsed = crate::parse::parse_log_line(entry);
        if let (Some(date), Some(to)) = (parsed.date, parsed.to) {
            if best.as_ref().is_none_or(|(d, _)| date >= *d) {
                best = Some((date, to));
            }
        }
    }
    best.map(|(_, status)| status)
}

/// Post-merge duplicate IDs (MW-A4): the side git history shows the
/// references meant keeps the id, the rest are re-slugged and their
/// references rewritten — `crate::lint_dupes` is the rule; this prints
/// its notes. The rewrite reaches every task that names the id, so it is
/// the whole store's repair.
fn fix_duplicate_ids(store: &RepoStore, pass: &mut Pass) -> Result<(), String> {
    if !pass.whole_store() {
        for id in crate::lint_dupes::duplicated_ids(store) {
            pass.leave(format!("duplicate id {id}"));
        }
        return Ok(());
    }
    let repaired = crate::lint_dupes::fix_duplicate_ids(store)?;
    for note in &repaired.notes {
        eprintln!("note: {}", crate::cli::sanitize(note));
    }
    pass.fixed += repaired.files;
    Ok(())
}
