//! `meshwork add` (PLAN 0.5): create a task file, print its id. Missing
//! `--verify` is a lint warning until set (MW-E2); `--from` records
//! provenance (MW-E4).

use crate::id::{mint_unique, slugify, IdGen};
use crate::write::yaml_scalar;
use std::fmt::Write as _;

#[derive(clap::Args)]
pub(crate) struct AddArgs {
    /// One-line title.
    #[arg(required_unless_present = "batch")]
    title: Option<String>,
    /// Several tasks at once from a file ("-" = stdin): concatenated task
    /// documents, `id:` omitted, local `handle:` names usable as @refs in
    /// needs/parent/from/relates; a key is its schema name or its flag's
    /// (`cat`, `doc`, `label`, `from`) — atomic, all files or none.
    #[arg(long, value_name = "FILE", conflicts_with_all = ["title", "cat", "label", "needs", "parent", "from", "relates", "to", "answers", "verify", "seq", "docs", "body"])]
    batch: Option<String>,
    /// Print the would-be task file(s), write nothing.
    #[arg(long)]
    dry_run: bool,
    /// Category slash-path, e.g. engine/spill.
    #[arg(long = "cat", alias = "category", value_name = "PATH")]
    cat: Option<String>,
    /// Cross-cutting label; repeatable.
    #[arg(long = "label", value_name = "LABEL")]
    label: Vec<String>,
    /// Hard dependency id (`repo#id` crosses repos); repeatable.
    #[arg(long = "needs", value_name = "ID")]
    needs: Vec<String>,
    /// Same-repo parent id; a parent never crosses repos.
    #[arg(long, value_name = "ID")]
    parent: Option<String>,
    /// Provenance: the task this one was discovered from.
    #[arg(long = "from", value_name = "ID")]
    from: Option<String>,
    /// Soft link to a related task (`repo#id` crosses repos); repeatable.
    #[arg(long = "relates", value_name = "ID")]
    relates: Vec<String>,
    /// Address this task to another repo as an ask (`repo` or `repo#id`);
    /// it stays in this store and surfaces in theirs.
    #[arg(long = "to", value_name = "REPO")]
    to: Option<String>,
    /// The ask (`repo#id`) this task answers; nothing is sent.
    #[arg(long = "answers", value_name = "GID")]
    answers: Option<String>,
    /// The close gate: a verify predicate — `exists`, `absent`, `contains`,
    /// `lacks`, `run cargo …`, `children done`, or `all(…)` of them;
    /// `verify --help` has the grammar. Text that is not keyword-led is
    /// legacy shell behind the approval gate.
    #[arg(long, value_name = "PREDICATE")]
    verify: Option<String>,
    /// Per-repo order weight, lower sooner; gaps of 10.
    #[arg(long, value_name = "N")]
    seq: Option<i64>,
    /// Doc link `path[#anchor]`, the anchor a heading's slug and the
    /// excerpt that section; `repo#path[#anchor]` for a registered
    /// sibling's doc; repeatable.
    #[arg(long = "docs", alias = "doc", value_name = "LINK")]
    docs: Vec<String>,
    /// Body prose at creation. `@<file>` reads the file, `-` reads
    /// stdin — the payload never transits shell quoting.
    #[arg(long, value_name = "TEXT|@FILE|-")]
    body: Option<String>,
}

pub(crate) fn run(args: &AddArgs, json: bool) -> Result<(), String> {
    if let Some(source) = &args.batch {
        return super::add_batch::run(source, args.dry_run, json);
    }
    let root = crate::cli::require_store_root()?;
    let config = crate::store::load_config(&root).map_err(|e| e.to_string())?;
    if args.parent.as_deref().is_some_and(|p| p.contains('#')) {
        return Err("parent must stay in-repo — hierarchy never crosses repos; \
                    use sequence.md tranches for portfolio grouping"
            .to_string());
    }

    let tasks_dir = root.join("docs").join("meshwork");
    let author = super::session::author()?;
    let seed = std::env::var("MESHWORK_ID_SEED").ok();
    let mut idgen = IdGen::from_seed_str(seed.as_deref());
    let id = mint_unique(&config.alias, &tasks_dir, &mut idgen).map_err(|e| e.to_string())?;

    let today = crate::clock::stamp();
    let title = args
        .title
        .as_deref()
        .unwrap_or_default()
        .replace(['\n', '\r'], " ");
    reject_control_fields(args, &title)?;
    if let Some(verify) = &args.verify {
        refuse_malformed(verify)?;
    }
    let mut targets: Vec<(&str, &str)> = args.needs.iter().map(|n| ("needs", n.as_str())).collect();
    targets.extend(args.parent.iter().map(|p| ("parent", p.as_str())));
    targets.extend(args.from.iter().map(|f| ("discovered-from", f.as_str())));
    targets.extend(args.relates.iter().map(|r| ("relates", r.as_str())));
    targets.extend(args.answers.iter().map(|a| ("answers", a.as_str())));
    check_edge_targets(&tasks_dir, &targets, &[])?;
    if let Some(to) = &args.to {
        warn_unresolvable_to(to, "");
    }
    warn_docs(&root, &args.docs);
    let fm = render_frontmatter(args, &id, &title, &today);

    // Body above the tail sections (mw-s3905fv, §6 ruling 2026-08-21):
    // the description finally has a CLI path at creation — before this,
    // every substantive body arrived by shell append, the damage source
    // the stray-tail lint repairs. Empty payload = no body block.
    let body = match &args.body {
        Some(raw) => {
            let payload = crate::cli::prose_payload(raw)?;
            crate::cli::reject_controls("body", &payload, true)?;
            crate::parse::refuse_open_fence(&payload)?;
            if !raw.starts_with('@') && raw != "-" {
                warn_inline_body(&payload);
            }
            if payload.trim().is_empty() {
                String::new()
            } else {
                format!("{payload}\n\n")
            }
        }
        None => String::new(),
    };
    let file = format!("---\n{fm}---\n\n{body}## log\n- {today} created\n");
    let path = tasks_dir.join(format!("{id}-{}.md", slugify(&title)));
    crate::write::refuse_unparseable(
        &path.file_name().unwrap_or_default().to_string_lossy(),
        &file,
    )?;
    let rel = format!(
        "docs/meshwork/{}",
        path.file_name().unwrap().to_string_lossy()
    );

    // §6: --dry-run prints the would-be file, writes nothing (mw-0wvndqa).
    if args.dry_run {
        if json {
            crate::cli::emit_json(
                "add",
                &serde_json::json!({ "id": id, "path": rel, "dry_run": true, "content": file }),
            );
        } else {
            println!("--- {rel}");
            print!("{file}");
        }
        return Ok(());
    }

    std::fs::create_dir_all(&tasks_dir).map_err(|e| e.to_string())?;
    crate::store_lock::write(&path, &file).map_err(|e| e.to_string())?;
    // Approve-at-mint (§12b as amended 2026-08-21, mw-2kgkn0j/mw-51x0wty):
    // authoring text through this clone's CLI IS the operator's approval —
    // record what `close --approve` would. Best-effort: a failed record
    // only restores the prompt (the cache is never a dependency, MW-A2).
    if let Some(verify) = &args.verify {
        if let Err(e) = crate::trust::record_approval(&root, &id, verify) {
            eprintln!("warning: could not record verify approval: {e}");
        }
    }

    announce(&root, &id, &rel, args, author.as_deref(), json);
    Ok(())
}

/// What a single `add` says once the file is written: the id and path,
/// then — when they apply — the question about a task in hand it was
/// filed from, and the session's tally.
fn announce(
    root: &std::path::Path,
    id: &str,
    rel: &str,
    args: &AddArgs,
    author: Option<&str>,
    json: bool,
) {
    super::session::record(root, author, super::session::Act::Filed, &[id]);
    let froms: Vec<&str> = args.from.iter().map(String::as_str).collect();
    let in_hand = super::session::in_hand(root, &froms, author);
    let tally = super::session::Tally::read(root, author);
    if json {
        crate::cli::emit_json(
            "add",
            &serde_json::json!({
                "id": id, "path": rel,
                "from_in_hand": in_hand.iter().map(super::session::InHand::json).collect::<Vec<_>>(),
                "session": super::session::tally_json(tally.as_ref()),
            }),
        );
    } else {
        println!("{id}");
        println!("  {rel}");
        for held in &in_hand {
            println!("{}", held.line());
        }
        if let Some(tally) = &tally {
            println!("{}", tally.line());
        }
        if args.verify.is_none() {
            eprintln!("note: no --verify set — lint will warn until it is");
        }
    }
}

/// Refuse controls before anything is minted (mw-3tzfqmq) — every
/// frontmatter-bound field takes the same door.
fn reject_control_fields(args: &AddArgs, title: &str) -> Result<(), String> {
    crate::cli::reject_controls("title", title, false)?;
    for (field, value) in [
        ("category", &args.cat),
        ("parent", &args.parent),
        ("discovered-from", &args.from),
        ("to", &args.to),
        ("answers", &args.answers),
        ("verify", &args.verify),
    ] {
        if let Some(value) = value {
            crate::cli::reject_controls(field, value, false)?;
        }
    }
    for (field, values) in [
        ("label", &args.label),
        ("needs", &args.needs),
        ("relates", &args.relates),
        ("docs link", &args.docs),
    ] {
        for value in values {
            crate::cli::reject_controls(field, value, false)?;
        }
    }
    Ok(())
}

/// The frontmatter body, key by key in the §2 order.
fn render_frontmatter(args: &AddArgs, id: &str, title: &str, today: &str) -> String {
    let mut fm = String::new();
    let _ = writeln!(fm, "id: {id}");
    let _ = writeln!(fm, "title: {}", yaml_scalar(title));
    fm.push_str("status: open\n");
    if let Some(cat) = &args.cat {
        let _ = writeln!(fm, "category: {}", yaml_scalar(cat));
    }
    if !args.label.is_empty() {
        let _ = writeln!(fm, "labels: [{}]", scalar_list(&args.label));
    }
    if !args.needs.is_empty() {
        let _ = writeln!(fm, "needs: [{}]", scalar_list(&args.needs));
    }
    if let Some(parent) = &args.parent {
        let _ = writeln!(fm, "parent: {}", yaml_scalar(parent));
    }
    if let Some(from) = &args.from {
        let _ = writeln!(fm, "discovered-from: {}", yaml_scalar(from));
    }
    if !args.relates.is_empty() {
        let _ = writeln!(fm, "relates: [{}]", scalar_list(&args.relates));
    }
    if let Some(to) = &args.to {
        let _ = writeln!(fm, "to: {}", yaml_scalar(to));
    }
    if let Some(answers) = &args.answers {
        let _ = writeln!(fm, "answers: {}", yaml_scalar(answers));
    }
    if let Some(verify) = &args.verify {
        let _ = writeln!(fm, "verify: {}", yaml_scalar(verify));
    }
    if !args.docs.is_empty() {
        fm.push_str("docs:\n");
        for link in &args.docs {
            let _ = writeln!(fm, "  - {}", yaml_scalar(link));
        }
    }
    if let Some(seq) = args.seq {
        let _ = writeln!(fm, "seq: {seq}");
    }
    let _ = writeln!(fm, "created: {today}");
    fm
}

/// mw-tkgvsdz: a same-repo edge target that does not exist is refused —
/// `add --from mw-mjwfxn` (a typo) once minted two dangling edges
/// silently. `known` carries ids not yet on disk (a batch's own). A
/// cross-repo target is the registry's business: warned when the
/// registry knows no such repo, or resolves it and finds no such task.
pub(crate) fn check_edge_targets(
    tasks_dir: &std::path::Path,
    targets: &[(&str, &str)],
    known: &[String],
) -> Result<(), String> {
    for (field, target) in targets {
        if let Some((repo, id)) = target.split_once('#') {
            warn_crossrepo_target(field, repo, id);
            continue;
        }
        if known.iter().any(|k| k == target)
            || crate::store::find_task_file(tasks_dir, target).is_some()
        {
            continue;
        }
        return Err(format!(
            "{field} target `{target}` does not exist in this store — check the id \
             (`meshwork search <words>`), or file the target first"
        ));
    }
    Ok(())
}

fn warn_crossrepo_target(field: &str, repo: &str, id: &str) {
    let Ok(Some(registry)) = crate::registry::quiet_load() else {
        return;
    };
    match registry.resolve(repo) {
        None => eprintln!(
            "warning: {field} target `{repo}#{id}` names no registered repo — it can never \
             resolve, and ready will block on it"
        ),
        Some((entry, _)) => {
            let Some(root) = &entry.path else { return };
            let sibling = root.join("docs").join("meshwork");
            if sibling.exists() && crate::store::find_task_file(&sibling, id).is_none() {
                eprintln!(
                    "warning: {field} target `{repo}#{id}` does not exist in {repo}'s store — \
                     ready will block on it until it does"
                );
            }
        }
    }
}

/// An ask whose `to:` names no registered repo can never surface anywhere
/// — say so at file time, not never (mw-r6g9bhe). A warning, not a
/// refusal: the registry may lag the repo. No registry, no verdict.
/// `prefix` names the document in a batch (`batch task 3: `), or nothing.
pub(crate) fn warn_unresolvable_to(to: &str, prefix: &str) {
    let repo = to.split('#').next().unwrap_or(to);
    let Ok(Some(registry)) = crate::registry::quiet_load() else {
        return;
    };
    if registry.resolve(repo).is_none() {
        eprintln!(
            "warning: {prefix}to: {to} — no registered repo named `{repo}`; the ask can never \
             surface there (register the repo in repos.toml, or fix the name)"
        );
    }
}

/// A docs link that dead-ends is said at add, not at the next lint.
pub(crate) fn warn_docs(root: &std::path::Path, docs: &[String]) {
    for link in docs {
        if let Some(err) = crate::docs::resolve(root, link).error {
            eprintln!("warning: docs: {link} — {err} (show --docs will dead-end)");
        }
    }
}

/// Inline prose that reached us carrying shell syntax may already have
/// been expanded on the way in — the pilot's backticked handoff was.
fn warn_inline_body(payload: &str) {
    if payload.contains('`') || payload.contains("$(") {
        eprintln!(
            "warning: --body text carries a backtick or $( — a shell may have expanded it on \
             the way in; author prose with --body @<file> or --body - (stdin), which never \
             transit shell quoting"
        );
    }
}

/// Refuse at authoring what close would refuse at the gate (mw-8e769q0):
/// a keyword-led verify that does not parse never reaches a file.
/// Legacy shell and well-formed DSL pass untouched. A `run` that no
/// runner of this clone satisfies is noted and written all the same:
/// another clone may have the runner.
pub(crate) fn refuse_malformed(verify: &str) -> Result<(), String> {
    match crate::verify_dsl::classify(verify) {
        crate::verify_dsl::Classified::Malformed(why) => {
            Err(crate::verify_dsl::malformed_refusal(verify, &why))
        }
        crate::verify_dsl::Classified::Dsl(preds) => {
            let unroutable = crate::cli::require_store_root()
                .ok()
                .and_then(|root| crate::verify_route::unroutable(&root, &preds));
            if let Some(why) = unroutable {
                eprintln!(
                    "note: verify `{verify}`: {why} \u{2014} it cannot close in this clone; \
                     written all the same, since another may have the runner"
                );
            }
            Ok(())
        }
        crate::verify_dsl::Classified::LegacyShell => Ok(()),
    }
}

fn scalar_list(items: &[String]) -> String {
    items
        .iter()
        .map(|s| crate::write::yaml_flow_scalar(s))
        .collect::<Vec<_>>()
        .join(", ")
}
