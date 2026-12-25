//! `add --batch <file|->` (mw-af4kbjy): several tasks in one atomic
//! operation. Input is concatenated §2 task documents — the exact on-disk
//! format — with `id:` omitted and a local-only `handle: <name>` key;
//! `@<name>` is legal anywhere an id is (needs, parent, discovered-from,
//! relates). meshwork mints real ids, rewrites the refs, and writes every
//! file or none: all validation happens before the first write. Handles
//! never persist to disk. `--dry-run` prints the would-be files.

use super::add_batch_keys::{parse_entry, refuse_unknown_keys, status_refusal, Entry};
use crate::id::{mint_unique, slugify, IdGen};
use crate::parse::{parse_task_str, ParsedTask};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::Read as _;

/// Frontmatter keys whose values are ids — the only places `@handle` refs
/// are resolved (a literal `@` in a title or verify stays untouched).
const EDGE_KEYS: &[&str] = &["needs", "parent", "discovered-from", "relates", "answers"];

pub(crate) fn run(source: &str, dry_run: bool, json: bool) -> Result<(), String> {
    let root = crate::cli::require_store_root()?;
    let config = crate::store::load_config(&root).map_err(|e| e.to_string())?;
    let tasks_dir = root.join("docs").join("meshwork");

    let input = if source == "-" {
        let mut buf = String::new();
        std::io::stdin()
            .read_to_string(&mut buf)
            .map_err(|e| format!("reading stdin: {e}"))?;
        buf
    } else {
        std::fs::read_to_string(source).map_err(|e| format!("reading {source}: {e}"))?
    };

    let entries = split_documents(&input)?;
    let (ids, by_handle) = mint(&entries, &config.alias, &tasks_dir)?;

    // Resolve refs + inject defaults, then validate EVERY document before
    // writing ANY file (partial failure writes nothing).
    let today = crate::clock::stamp();
    let author = super::session::author()?;
    let mut files: Vec<(std::path::PathBuf, String, String)> = Vec::new(); // (path, rel, text)
    let mut verifies: Vec<Option<String>> = Vec::new();
    // Per task, the question it was filed holding for the director.
    let mut questions: Vec<Option<String>> = Vec::new();
    let mut froms: Vec<String> = Vec::new();
    let mut needs = crate::cycle::Edges::new();
    let mut parents = crate::cycle::Edges::new();
    for (i, (entry, id)) in entries.iter().zip(&ids).enumerate() {
        let n = i + 1;
        let text = render_task(entry, id, &today, &by_handle)
            .map_err(|e| format!("batch task {n}: {e}"))?;
        let file_name = format!("{id}-{}.md", slug_of(&entry.fm));
        let task = match parse_task_str(&file_name, &text) {
            ParsedTask::Valid(t) => t,
            ParsedTask::Invalid(inv) => {
                let key = key_at_error(&text, &inv.error)
                    .map(|k| format!("`{k}:` "))
                    .unwrap_or_default();
                return Err(format!(
                    "batch task {n}: {key}{} — nothing written",
                    inv.error
                ));
            }
        };
        validate_task(&root, &tasks_dir, &task, &ids)
            .map_err(|e| format!("batch task {n}: {e} — nothing written"))?;
        let (text, question) =
            held(entry, &task, text).map_err(|e| format!("batch task {n}: {e}"))?;
        questions.push(question);
        verifies.push(task.verify.clone());
        froms.extend(task.discovered_from.clone());
        needs.insert(id.clone(), task.needs.clone());
        parents.insert(id.clone(), task.parent.iter().cloned().collect());
        warn_unresolvable_to(&task, n);
        files.push((
            tasks_dir.join(&file_name),
            format!("docs/meshwork/{file_name}"),
            text,
        ));
    }
    refuse_cycles(&ids, &entries, &needs, &parents)?;

    // §6: --dry-run prints the would-be files, writes nothing. With --json
    // the files travel inside the one envelope — never a text dump with
    // JSON appended (MW-C3, mw-0wvndqa).
    let report = Report {
        ids: &ids,
        files: &files,
        questions: &questions,
    };
    if dry_run {
        if json {
            emit(json, &report, true, &Afterword::default());
        } else {
            for (_, rel, text) in &files {
                println!("--- {rel}");
                print!("{text}");
            }
        }
        return Ok(());
    }

    std::fs::create_dir_all(&tasks_dir).map_err(|e| e.to_string())?;
    for (path, _, text) in &files {
        crate::store_lock::write(path, text).map_err(|e| e.to_string())?;
    }
    // Approve-at-mint (§12b, mw-9dq6850): a batch document is authored
    // through this clone's CLI the same as `add --verify` — record each
    // minted verify at write. Best-effort: a failed record only restores
    // the prompt (the cache is never a dependency, MW-A2).
    for (id, verify) in ids.iter().zip(&verifies) {
        if let Some(v) = verify {
            if let Err(e) = crate::trust::record_approval(&root, id, v) {
                eprintln!("warning: could not record verify approval: {e}");
            }
        }
    }
    let afterword = Afterword::read(&root, &ids, &froms, author.as_deref());
    emit(json, &report, false, &afterword);
    Ok(())
}

/// One id per entry, and the ids its handles name. The generator is one
/// across the batch, so seeded runs stay deterministic, and each id is
/// collision-checked against disk and the batch itself, whose files do not
/// exist yet.
fn mint(
    entries: &[Entry],
    alias: &str,
    tasks_dir: &std::path::Path,
) -> Result<(Vec<String>, BTreeMap<String, String>), String> {
    let seed = std::env::var("MESHWORK_ID_SEED").ok();
    let mut idgen = IdGen::from_seed_str(seed.as_deref());
    let mut ids: Vec<String> = Vec::new();
    for _ in entries {
        let id = loop {
            let id = mint_unique(alias, tasks_dir, &mut idgen).map_err(|e| e.to_string())?;
            if !ids.contains(&id) {
                break id;
            }
        };
        ids.push(id);
    }
    let mut by_handle: BTreeMap<String, String> = BTreeMap::new();
    for (entry, id) in entries.iter().zip(&ids) {
        if let Some(h) = &entry.handle {
            if by_handle.insert(h.clone(), id.clone()).is_some() {
                return Err(format!(
                    "duplicate handle `{h}` — handles are batch-local names and must be unique"
                ));
            }
        }
    }
    Ok((ids, by_handle))
}

/// The text a document is filed as, and the question it is filed holding.
/// One that carries a question for the director is filed as `block
/// --director` leaves a task, in the batch's own write: the key on an open
/// task holds nothing. `status: blocked` with no question is refused, as
/// every other non-open status is.
fn held(
    entry: &Entry,
    task: &crate::parse::Task,
    text: String,
) -> Result<(String, Option<String>), String> {
    let held =
        super::transition::filed_held(&text, task).map_err(|e| format!("{e} — nothing written"))?;
    match held {
        Some(held) => {
            let question = task.director_question.as_deref().map(str::trim);
            Ok((held, question.map(str::to_string)))
        }
        None if entry.blocked => Err(status_refusal("blocked")),
        None => Ok((text, None)),
    }
}

/// The batch as it is reported, a row per task.
struct Report<'a> {
    ids: &'a [String],
    /// (path, repo-relative path, text)
    files: &'a [(std::path::PathBuf, String, String)],
    /// The question each task was filed holding for the director.
    questions: &'a [Option<String>],
}

/// What a batch that wrote its files says after listing them: the tasks in
/// hand it filed from, and the session's tally — once, for the whole batch.
#[derive(Default)]
struct Afterword {
    in_hand: Vec<super::session::InHand>,
    tally: Option<super::session::Tally>,
}

impl Afterword {
    /// Note every minted id for the session, then read what follows.
    fn read(
        root: &std::path::Path,
        ids: &[String],
        froms: &[String],
        author: Option<&str>,
    ) -> Self {
        let minted: Vec<&str> = ids.iter().map(String::as_str).collect();
        super::session::record(root, author, super::session::Act::Filed, &minted);
        let froms: Vec<&str> = froms.iter().map(String::as_str).collect();
        Self {
            in_hand: super::session::in_hand(root, &froms, author),
            tally: super::session::Tally::read(root, author),
        }
    }
}

/// The per-document checks every batch task passes before any file is
/// written: parent in-repo, the verify well-formed, every same-repo edge
/// target on disk or in this batch (mw-tkgvsdz), docs links warned.
fn validate_task(
    root: &std::path::Path,
    tasks_dir: &std::path::Path,
    task: &crate::parse::Task,
    batch_ids: &[String],
) -> Result<(), String> {
    if task.parent.as_deref().is_some_and(|p| p.contains('#')) {
        return Err("parent must stay in-repo — hierarchy never crosses repos".to_string());
    }
    if let Some(v) = &task.verify {
        super::add::refuse_malformed(v)?;
    }
    let mut targets: Vec<(&str, &str)> = task.needs.iter().map(|n| ("needs", n.as_str())).collect();
    targets.extend(task.parent.iter().map(|p| ("parent", p.as_str())));
    targets.extend(
        task.discovered_from
            .iter()
            .map(|f| ("discovered-from", f.as_str())),
    );
    targets.extend(task.relates.iter().map(|r| ("relates", r.as_str())));
    targets.extend(task.answers.iter().map(|a| ("answers", a.as_str())));
    super::add::check_edge_targets(tasks_dir, &targets, batch_ids)?;
    super::add::warn_docs(root, &task.docs);
    Ok(())
}

/// A batch whose own documents loop — a task that needs itself or is its
/// own parent, or a ring of either edge — is refused whole. The ids are
/// minted here and no task on disk can point at one, so the batch's own
/// edges are the only ones that can close a cycle. A task is named as its
/// author wrote it: `@handle`, else its place in the batch.
fn refuse_cycles(
    ids: &[String],
    entries: &[Entry],
    needs: &crate::cycle::Edges,
    parents: &crate::cycle::Edges,
) -> Result<(), String> {
    let name = |id: &str| -> String {
        let n = ids.iter().position(|i| i == id).unwrap_or_default();
        entries
            .get(n)
            .and_then(|e| e.handle.as_ref())
            .map_or_else(|| format!("task {}", n + 1), |h| format!("@{h}"))
    };
    for (kind, edges, own) in [
        ("needs", needs, "cannot need itself"),
        ("parent", parents, "cannot be its own parent"),
    ] {
        for (n, id) in ids.iter().enumerate() {
            for target in edges.get(id).into_iter().flatten() {
                let Some(path) = crate::cycle::closing(edges, id, target) else {
                    continue;
                };
                let n = n + 1;
                if target == id {
                    return Err(format!("batch task {n}: a task {own} — nothing written"));
                }
                let path: Vec<String> = path.iter().map(|id| name(id)).collect();
                return Err(format!(
                    "batch task {n}: {kind} cycle: {} — nothing written",
                    path.join(" → ")
                ));
            }
        }
    }
    Ok(())
}

/// An ask whose `to:` names no registered repo can never surface anywhere
/// — say so at file time, not never (mw-r6g9bhe); the same door as
/// `add --to` and `set --to`.
fn warn_unresolvable_to(task: &crate::parse::Task, n: usize) {
    if let Some(to) = task.to.as_deref() {
        super::add::warn_unresolvable_to(to, &format!("batch task {n}: "));
    }
}

fn emit(json: bool, report: &Report, dry: bool, afterword: &Afterword) {
    let rows = report.ids.iter().zip(report.files).zip(report.questions);
    if json {
        let tasks: Vec<_> = rows
            .map(|((id, (_, rel, text)), question)| {
                let mut task = serde_json::json!({ "id": id, "path": rel });
                if dry {
                    task["content"] = text.as_str().into();
                }
                if let Some(question) = question {
                    task["director_question"] = question.as_str().into();
                }
                task
            })
            .collect();
        let mut data = serde_json::json!({ "tasks": tasks, "dry_run": dry });
        if !dry {
            data["from_in_hand"] = afterword
                .in_hand
                .iter()
                .map(super::session::InHand::json)
                .collect();
            data["session"] = super::session::tally_json(afterword.tally.as_ref());
        }
        crate::cli::emit_json("add", &data);
    } else {
        for ((id, (_, rel, _)), question) in rows {
            println!("{id}");
            println!("  {rel}");
            if question.is_some() {
                println!("{}", super::director_question::filed_line(id));
            }
        }
        for held in &afterword.in_hand {
            println!("{}", held.line());
        }
        if let Some(tally) = &afterword.tally {
            println!("{}", tally.line());
        }
    }
}

/// Split concatenated §2 documents. A top-level `---` opens a frontmatter
/// block; the matching `---` closes it; body runs until the next opener.
/// A `---` inside a fenced code block is body content, never a boundary —
/// task bodies quoting meshwork's own format are the common case in this
/// very store. (A bare unfenced `---` hr inside a batch body still starts
/// a new document — batch bodies use `***` for rules.)
fn split_documents(input: &str) -> Result<Vec<Entry>, String> {
    let mut docs = Vec::new();
    let mut lines = input.lines().peekable();
    loop {
        while lines.peek().is_some_and(|l| l.trim().is_empty()) {
            lines.next();
        }
        let Some(first) = lines.next() else { break };
        if first.trim_end() != "---" {
            return Err(format!(
                "expected `---` to open a task document, got `{first}`"
            ));
        }
        let mut fm = String::new();
        loop {
            let Some(line) = lines.next() else {
                return Err("unclosed frontmatter fence in batch input".to_string());
            };
            if line.trim_end() == "---" {
                break;
            }
            fm.push_str(line);
            fm.push('\n');
        }
        let mut body = String::new();
        let mut fence = crate::parse::Fence::default();
        while let Some(line) = lines.peek() {
            if !fence.in_fence() && line.trim_end() == "---" {
                break;
            }
            let line = lines.next().unwrap_or_default();
            fence.observe(line);
            body.push_str(line);
            body.push('\n');
        }
        let n = docs.len() + 1;
        crate::parse::refuse_open_fence(&body).map_err(|e| format!("batch task {n}: {e}"))?;
        docs.push(parse_entry(&fm, body.trim()).map_err(|e| format!("batch task {n}: {e}"))?);
    }
    if docs.is_empty() {
        return Err("empty batch — no task documents found".to_string());
    }
    refuse_unknown_keys(&docs)?;
    Ok(docs)
}

/// The frontmatter key on the line a YAML error names — `at line L column
/// C` counts from the first line after the opening fence — so a refusal
/// says what to fix, not a column in a document the author never saw
/// rendered.
fn key_at_error(text: &str, error: &str) -> Option<String> {
    let after = error.rsplit("at line ").next()?;
    let l: usize = after.split(' ').next()?.parse().ok()?;
    let line = text.strip_prefix("---\n")?.lines().nth(l.checked_sub(1)?)?;
    let (key, _) = line.split_once(':')?;
    (key.chars().next().is_some_and(|c| c.is_ascii_alphabetic())
        && key.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'))
    .then(|| key.to_string())
}

/// The minted-id document: id first, refs resolved, `add`'s defaults
/// injected when absent (status: open, created, the created log line).
fn render_task(
    entry: &Entry,
    id: &str,
    today: &str,
    by_handle: &BTreeMap<String, String>,
) -> Result<String, String> {
    let mut fm = format!("id: {id}\n");
    let mut in_edge_block = false;
    let mut has_status = false;
    let mut has_created = false;
    for line in entry.fm.lines() {
        let top_level = line.chars().next().is_some_and(|c| c.is_ascii_alphabetic());
        if top_level {
            let key = line.split(':').next().unwrap_or_default();
            in_edge_block = EDGE_KEYS.contains(&key);
            has_status |= key == "status";
            has_created |= key == "created";
        }
        // Edge values (inline or block items under an edge key) get their
        // @handles resolved; everything else passes through byte-for-byte.
        if in_edge_block {
            fm.push_str(&resolve_refs(line, by_handle)?);
        } else {
            fm.push_str(line);
        }
        fm.push('\n');
    }
    if !has_status {
        fm.push_str("status: open\n");
    }
    if !has_created {
        let _ = writeln!(fm, "created: {today}");
    }

    let mut text = format!("---\n{fm}---\n");
    if !entry.body.is_empty() {
        let _ = writeln!(text, "{}", entry.body);
    }
    // A heading line of its own, outside a fence: prose that names the
    // section is no section.
    let lines: Vec<&str> = entry.body.lines().collect();
    let fenced = crate::parse::fenced_lines(&lines);
    let has_log = (0..lines.len()).any(|i| !fenced[i] && lines[i].trim_end() == "## log");
    if !has_log {
        let _ = write!(text, "\n## log\n- {today} created\n");
    }
    Ok(text)
}

/// Replace every `@name` in an edge line with its minted id; a ref to a
/// handle nobody declared fails the whole batch.
fn resolve_refs(line: &str, by_handle: &BTreeMap<String, String>) -> Result<String, String> {
    let mut out = String::new();
    let mut rest = line;
    while let Some(pos) = rest.find('@') {
        out.push_str(&rest[..pos]);
        let after = &rest[pos + 1..];
        let end = after
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '-'))
            .unwrap_or(after.len());
        let name = &after[..end];
        let id = by_handle.get(name).ok_or(format!(
            "unknown handle `@{name}` — declare `handle: {name}` on a sibling task in the batch"
        ))?;
        out.push_str(id);
        rest = &after[end..];
    }
    out.push_str(rest);
    Ok(out)
}

/// Slug from the entry's own title line (pre-parse — the real parse runs
/// on the rendered document).
fn slug_of(fm: &str) -> String {
    let title = fm
        .lines()
        .find_map(|l| l.strip_prefix("title:"))
        .unwrap_or_default()
        .trim();
    slugify(title.trim_matches('"'))
}
