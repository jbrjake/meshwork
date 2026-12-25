//! `start` / `block --reason` / `drop [--reason]` / `reopen` (PLAN 0.6;
//! MW-E1/E3):
//! one-frontmatter-line status edits plus a dated log append — never a
//! full-file rewrite (MW-I1). `start` also records an advisory `claimed-by:`
//! when the MW-K1 chain yields an identity; close/drop/reopen release it
//! (mw-tb6gdr9 — a claim coordinates, it never locks).

use crate::edit::{append_section_entry, remove_scalar, set_scalar};
use crate::parse::{ParsedTask, Status};
use crate::write::yaml_scalar;

#[derive(clap::Args)]
pub(crate) struct IdArg {
    /// Task id (e.g. az-k7f3).
    pub(crate) id: String,
}

#[derive(clap::Args)]
pub(crate) struct StartArgs {
    /// Task id (e.g. az-k7f3).
    pub(super) id: String,
    /// Claim identity — self-professed, advisory (falls back to
    /// `$MESHWORK_AUTHOR`, then config `default_author`). No identity
    /// resolving = no claim; the start still happens.
    #[arg(long = "as", value_name = "AUTHOR")]
    author: Option<String>,
}

#[derive(clap::Args)]
#[command(group(clap::ArgGroup::new("why").required(true).multiple(true).args(["reason", "director"])))]
pub(crate) struct BlockArgs {
    /// Task id (e.g. az-k7f3).
    pub(super) id: String,
    /// Blocker + unblock condition — a bare "blocked" helps no one at
    /// session start. Required unless --director is given.
    #[arg(long, value_name = "TEXT")]
    reason: Option<String>,
    /// A question only the director can answer, held as state: prime leads
    /// with it until `reopen --answer` records the reply.
    #[arg(long, value_name = "QUESTION")]
    director: Option<String>,
}

#[derive(clap::Args)]
pub(crate) struct ReopenArgs {
    /// Task id (e.g. az-k7f3).
    pub(super) id: String,
    /// The director's reply to the question the task holds, in their words:
    /// recorded as a quoted comment, and the task is released. `@<file>`
    /// reads the file, `-` reads stdin.
    #[arg(long, value_name = "TEXT|@FILE|-")]
    answer: Option<String>,
}

/// What a transition carries with the status change.
#[derive(Clone, Copy, Default)]
struct Carry<'a> {
    /// The reason, for the field and the log line.
    reason: Option<&'a str>,
    /// Who claims the task as it goes to `doing`.
    claim: Option<&'a str>,
    /// `block --director`: the question held with the block.
    director: Option<&'a str>,
    /// `reopen --answer`: the director's reply and who recorded it.
    answer: Option<&'a super::director_question::Answer>,
}

#[derive(clap::Args)]
pub(crate) struct DropArgs {
    /// Task id (e.g. az-k7f3).
    pub(super) id: String,
    /// Why the work is not happening — recorded on the log entry.
    /// Required when the task is doing or is an ask to another repo;
    /// otherwise optional: some drops are self-evident.
    #[arg(long, value_name = "TEXT")]
    reason: Option<String>,
}

pub(crate) fn start(args: &StartArgs, json: bool) -> Result<(), String> {
    let root = crate::cli::require_store_root()?;
    // Capture-before-verifiable gate (mw-6wdpz1b, director-ruled): filing
    // without a verify: is legal; STARTING is not — writing the done-test
    // is the first unit of the work itself. Waive stays a close-time
    // concept for the genuinely unverifiable; this is the not-yet-specified.
    let tasks_dir = root.join("docs").join("meshwork");
    let who = super::session::Claimant::resolve(&root, args.author.as_deref())?;
    let standing = who.as_ref().is_some_and(|w| w.standing);
    let claimant = who.map(|w| w.name);
    // The claimant lands in `claimed-by:` frontmatter — same door
    // (mw-3tzfqmq), whichever link of the identity chain supplied it.
    if let Some(claimant) = claimant.as_deref() {
        crate::cli::reject_controls("author", claimant, false)?;
    }
    if let Some(located) = crate::archive::locate(&tasks_dir, &args.id) {
        let path = located.path().to_path_buf();
        if let ParsedTask::Valid(t) = located.parse() {
            // Already in this claimant's hands: the start it asks for has
            // happened. Say so and stop — a refusal here is a second call
            // to learn nothing. Another claimant's task is theirs, and an
            // unclaimed one is nobody's: both fall through to the gate.
            if let Some(holder) = claimant.as_deref() {
                if t.status == Status::Doing && t.claimed_by.as_deref() == Some(holder) {
                    held(&args.id, holder, standing, json);
                    return Ok(());
                }
            }
            // The status refusal first: a task already doing, or done in
            // the archive, runs nothing — a `run cargo test` verify would
            // otherwise build for minutes ahead of the refusal.
            status_gate("start", &args.id, t.status, &[Status::Open])?;
            match t.verify.as_deref().map(str::trim) {
                None | Some("") => {
                    return Err(format!(
                        "cannot start {id}: needs-verify — write the done-test first: \
                         `meshwork set {id} --verify '<cmd>'`, then start",
                        id = args.id
                    ));
                }
                // The red-check may run for minutes and may call a verb:
                // it runs outside the lock, and `transition` reads again.
                Some(verify) => {
                    crate::store_lock::release();
                    let checked = super::red_check::red_check(&root, &path, &args.id, verify);
                    crate::store_lock::hold(&root)?;
                    checked?;
                }
            }
        }
    }
    let carry = Carry {
        claim: claimant.as_deref(),
        ..Carry::default()
    };
    transition(
        "start",
        &args.id,
        &[Status::Open],
        Status::Doing,
        carry,
        json,
    )?;
    if let (true, false, Some(name)) = (standing, json, claimant.as_deref()) {
        println!(
            "claimed as {}, {}",
            crate::cli::sanitize(name),
            super::session::Claimant::STANDING
        );
    }
    Ok(())
}

/// `start` on a task its claimant already holds: nothing is written. Under
/// a standing name the holder may be another session, and that is said.
fn held(id: &str, holder: &str, standing: bool, json: bool) {
    if json {
        let mut data =
            serde_json::json!({ "id": id, "from": "doing", "to": "doing", "held": true });
        if standing {
            data["told_apart"] = serde_json::Value::Bool(false);
        }
        crate::cli::emit_json("start", &data);
    } else if standing {
        println!(
            "{id} is already doing \u{2014} claimed by {}, {}; leave it unless this session \
             started it",
            crate::cli::sanitize(holder),
            super::session::Claimant::STANDING
        );
    } else {
        println!(
            "{id} is already doing \u{2014} claimed by {}; nothing changed",
            crate::cli::sanitize(holder)
        );
    }
}

pub(crate) fn block(args: &BlockArgs, json: bool) -> Result<(), String> {
    for (field, text) in [("reason", &args.reason), ("director", &args.director)] {
        if let Some(text) = text {
            crate::cli::reject_controls(field, text, false)?;
            if text.trim().is_empty() {
                return Err(format!("cannot block {}: --{field} is empty", args.id));
            }
        }
    }
    if reblock(args, json)? {
        return Ok(());
    }
    let carry = Carry {
        reason: args.reason.as_deref(),
        director: args.director.as_deref(),
        ..Carry::default()
    };
    transition(
        "block",
        &args.id,
        &[Status::Open, Status::Doing],
        Status::Blocked,
        carry,
        json,
    )
}

/// `block` on a task that is already blocked: the reason moves on, and so
/// does a question held for the director. A stale one reads to the next
/// session as a standing gate, and there was no way to change it but a
/// hand-edit. The status does not move, so this is a note in the log and
/// never a transition — one block stays one block in every count. Returns
/// whether the call was this case.
fn reblock(args: &BlockArgs, json: bool) -> Result<bool, String> {
    let root = crate::cli::require_store_root()?;
    let tasks_dir = root.join("docs").join("meshwork");
    let Some(located) = crate::archive::locate(&tasks_dir, &args.id) else {
        return Ok(false);
    };
    let ParsedTask::Valid(task) = located.parse() else {
        return Ok(false);
    };
    if task.status != Status::Blocked {
        return Ok(false);
    }
    // Each field the call names, with what the log says when it moves.
    let reason = args
        .reason
        .as_deref()
        .filter(|r| task.blocked_reason.as_deref() != Some(*r));
    let director = args
        .director
        .as_deref()
        .filter(|q| task.director_question.as_deref() != Some(*q));
    let asked = if task.director_question.is_some() {
        "question for the director replaced"
    } else {
        "question for the director recorded"
    };
    let mut moved = Vec::new();
    let mut text = located.read()?;
    for (key, value, what, logged) in [
        ("director-question", director, asked, asked),
        (
            "blocked-reason",
            reason,
            "reason replaced",
            "block reason replaced",
        ),
    ] {
        let Some(value) = value else { continue };
        text = set_scalar(&text, key, Some(&yaml_scalar(value)))?;
        let entry = format!("{} {logged} \u{2014} {value}", crate::clock::stamp());
        text = append_section_entry(&text, "log", &entry);
        moved.push(what);
    }
    if !moved.is_empty() {
        located.write(&text)?;
    }
    if json {
        let mut data = serde_json::json!({
            "id": args.id, "from": "blocked", "to": "blocked", "reason": args.reason,
        });
        if let Some(question) = &args.director {
            data["director_question"] = question.as_str().into();
        }
        crate::cli::emit_json("block", &data);
    } else if !moved.is_empty() {
        println!("{} blocked \u{2014} {}", args.id, moved.join(", "));
    } else if args.director.is_some() {
        println!(
            "{} already holds that question for the director; nothing changed",
            args.id
        );
    } else {
        println!(
            "{} is already blocked with that reason; nothing changed",
            args.id
        );
    }
    Ok(true)
}

pub(crate) fn drop(args: &DropArgs, json: bool) -> Result<(), String> {
    if let Some(reason) = &args.reason {
        crate::cli::reject_controls("reason", reason, false)?;
    } else {
        // A task in hand, or an ask another repo can see, does not go
        // without a word. Asked only of a task `drop` would take: any
        // other status is the transition's refusal to make.
        let tasks_dir = crate::cli::require_store_root()?
            .join("docs")
            .join("meshwork");
        let parsed = crate::archive::locate(&tasks_dir, &args.id).map(|found| found.parse());
        if let Some(ParsedTask::Valid(task)) = parsed {
            if matches!(task.status, Status::Open | Status::Doing | Status::Blocked) {
                super::dropped::Dropped::of(&task).demand_reason(&args.id)?;
            }
        }
    }
    // Scan BEFORE the write (mw-kkvs8zq): a found-but-broken registry is
    // the mw-k7r5 loud error, and it must fire with nothing yet changed.
    // No registry anywhere = no cross-repo namespace = no scan (quiet).
    let scan = match crate::registry::quiet_load()? {
        Some(registry) => {
            let root = crate::cli::require_store_root()?;
            crate::registry_hygiene::inbound_needs(&registry, &root, &args.id)
        }
        None => None,
    };
    let carry = Carry {
        reason: args.reason.as_deref(),
        ..Carry::default()
    };
    transition(
        "drop",
        &args.id,
        &[Status::Open, Status::Doing, Status::Blocked],
        Status::Dropped,
        carry,
        json,
    )?;
    // Advisory, stderr, both modes: only done/dropped satisfies a
    // dependency, and these needs were just cleared by a drop — the
    // needed work never happened. The drop itself always proceeds;
    // refusal is a §6 question this verb does not take.
    if let Some(scan) = scan {
        for h in &scan.hits {
            eprintln!(
                "warning: {} needs {} — cleared by a drop, not a done; \
                 the needed work never happened",
                h.src_gid, h.target
            );
        }
        for (repo, why) in &scan.unscanned {
            eprintln!(
                "warning: {repo} unscanned ({why}) — inbound needs on {}#{} \
                 may hide there",
                scan.self_name, args.id
            );
        }
    }
    Ok(())
}

pub(crate) fn reopen(args: &ReopenArgs, json: bool) -> Result<(), String> {
    // A task that holds a question for the director leaves `blocked` with the
    // reply or not at all: released without it, the question was answered
    // by whoever ran the verb.
    let root = crate::cli::require_store_root()?;
    let answer = super::director_question::answer_for(&root, &args.id, args.answer.as_deref())?;
    let carry = Carry {
        answer: answer.as_ref(),
        ..Carry::default()
    };
    // The missing inverse: without it every unblock is a hand-edit (§6),
    // and a task dropped by mistake stays dropped.
    transition(
        "reopen",
        &args.id,
        &[
            Status::Blocked,
            Status::Doing,
            Status::Done,
            Status::Dropped,
        ],
        Status::Open,
        carry,
        json,
    )
}

/// The one status refusal every transition shares — `start` applies it
/// ahead of its red-check so a refused start runs nothing.
fn status_gate(
    verb: &str,
    id: &str,
    status: Status,
    allowed_from: &[Status],
) -> Result<(), String> {
    if allowed_from.contains(&status) {
        return Ok(());
    }
    Err(format!(
        "cannot {verb} {id}: status is {}, needs one of [{}]",
        status.as_str(),
        allowed_from
            .iter()
            .map(|s| s.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    ))
}

fn transition(
    verb: &str,
    id: &str,
    allowed_from: &[Status],
    to: Status,
    carry: Carry,
    json: bool,
) -> Result<(), String> {
    let root = crate::cli::require_store_root()?;
    let tasks_dir = root.join("docs").join("meshwork");
    let Some(located) = crate::archive::locate(&tasks_dir, id) else {
        return Err(format!("{id} not found in {}", tasks_dir.display()));
    };
    let task = match located.parse() {
        ParsedTask::Valid(t) => t,
        ParsedTask::Invalid(inv) => {
            return Err(format!(
                "{id} is invalid ({}) — repair it (lint --fix) before transitioning",
                inv.error
            ))
        }
    };
    status_gate(verb, id, task.status, allowed_from)?;

    // A bundled document comes back out as a file of its own first
    // (mw-bvxpeef) — reopen is the one transition a terminal task takes,
    // and the relocation below then carries the file to the root.
    let path = if located.bundled() {
        crate::archive::extract(&tasks_dir, id)?
    } else {
        located.path().to_path_buf()
    };
    // Terminal tasks live in archive/; reopen brings the file back
    // (mw-45e2qf4 — the graph never notices, only the directory does).
    let terminal = matches!(to, Status::Done | Status::Dropped);
    crate::store::refuse_occupied(&path, terminal, id)?;
    let text = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
    let text = rewritten(&text, &task, to, &carry)?;
    crate::store_lock::write(&path, &text).map_err(|e| e.to_string())?;
    crate::store::relocate_for_status(&path, terminal).map_err(|e| e.to_string())?;

    // `start` is where a task's linked documents get read or do not: say
    // how many there are and what prints them. The excerpts stay behind
    // `show --docs`.
    let linked = (verb == "start").then_some(task.docs.len());
    let unwired = if verb == "start" {
        unwired_around(&root, id)
    } else {
        Vec::new()
    };
    let dropped = (verb == "drop").then(|| super::dropped::Dropped::of(&task));
    let unanswered = super::director_question::unanswered(&task).filter(|_| carry.answer.is_none());
    // A held question, or its answer, says so on the transition line.
    let director_note = match (carry.director, carry.answer) {
        (Some(_), _) => Some(super::director_question::REASON),
        (_, Some(_)) => Some(super::director_question::ANSWERED),
        _ => None,
    };
    if json {
        let mut data = serde_json::json!({
            "id": id, "from": task.status.as_str(), "to": to.as_str(),
            "reason": carry.reason.or(carry.director.map(|_| super::director_question::REASON)),
        });
        if let Some(question) = carry.director {
            data["director_question"] = question.into();
        }
        if let Some(answer) = carry.answer {
            data["director_question"] = task.director_question.clone().into();
            data["answer"] = answer.text.as_str().into();
        }
        if let Some(question) = unanswered {
            data["director_question_unanswered"] = question.into();
        }
        if let Some(dropped) = &dropped {
            data["ask_to"] = dropped.ask_to().into();
        }
        if let Some(n) = linked {
            data["docs"] = n.into();
            data["unwired"] = unwired
                .iter()
                .map(|u| serde_json::json!({ "id": u.id, "status": u.status, "title": u.title }))
                .collect();
        }
        crate::cli::emit_json(verb, &data);
    } else {
        let note = director_note.map_or(String::new(), |n| format!(" \u{2014} {n}"));
        println!("{id} {}→{}{note}", task.status.as_str(), to.as_str());
        if carry.director.is_some() {
            super::director_question::print_release(id);
        }
        if let Some(question) = unanswered {
            super::director_question::print_unanswered(question);
        }
        if let Some(dropped) = &dropped {
            dropped.print(id);
        }
        match linked {
            Some(1) => println!("docs: 1 linked — show {id} --docs prints it"),
            Some(n) if n > 1 => println!("docs: {n} linked — show {id} --docs prints them"),
            _ => {}
        }
        if !unwired.is_empty() {
            println!(
                "named with no edge between them ({}) — `dep add {id} --needs <that>` if this \
                 cannot run first, `set {id} --relates <that>` if it can:",
                unwired.len()
            );
            for u in &unwired {
                println!(
                    "{}",
                    crate::cli::sanitize(&format!("  {}  {}  [{}]", u.id, u.title, u.status))
                );
            }
        }
    }
    Ok(())
}

/// The text of a task filed holding a question for the director, or `None`
/// when its document carries none: what `block --director` writes over the
/// same task filed open, by the function that writes it. `text` is the
/// task as filed open and `task` its parse. The document's own two keys
/// come out first, so the verb's lines land where the verb puts them.
pub(super) fn filed_held(text: &str, task: &crate::parse::Task) -> Result<Option<String>, String> {
    let Some((question, reason)) = super::director_question::filed(task)? else {
        return Ok(None);
    };
    let text = remove_scalar(text, "director-question")?;
    let text = remove_scalar(&text, "blocked-reason")?;
    let carry = Carry {
        reason,
        director: Some(question),
        ..Carry::default()
    };
    rewritten(&text, task, Status::Blocked, &carry).map(Some)
}

/// The task file's text after a transition: the status, the fields a
/// status change carries with it, and the dated log line.
fn rewritten(
    text: &str,
    task: &crate::parse::Task,
    to: Status,
    carry: &Carry,
) -> Result<String, String> {
    use super::director_question::{
        answer_comment, block_note, unanswered, unanswered_entry, ANSWERED, REASON,
    };
    let (reason, claim) = (carry.reason, carry.claim);
    let mut text = set_scalar(text, "status", Some(to.as_str()))?;
    // A held question is its own reason when no prose came with it: a
    // blocked task always has one.
    let blocked_reason = reason.or(carry.director.map(|_| REASON));
    match (to, blocked_reason) {
        (Status::Blocked, Some(reason)) => {
            text = set_scalar(&text, "blocked-reason", Some(&yaml_scalar(reason)))?;
            if let Some(question) = carry.director {
                text = set_scalar(&text, "director-question", Some(&yaml_scalar(question)))?;
            }
        }
        // Leaving blocked clears the reason but keeps the key — matching
        // the normative example's empty `blocked-reason:` line (DESIGN §2).
        // The question goes whole: it is state, and the state is over.
        (_, _) if task.status == Status::Blocked => {
            if task.blocked_reason.is_some() {
                text = set_scalar(&text, "blocked-reason", None)?;
            }
            if task.director_question.is_some() {
                text = remove_scalar(&text, "director-question")?;
            }
        }
        _ => {}
    }
    // Only an answer releases a question; one that leaves any other way
    // is logged as unanswered, ahead of the transition that took it.
    if let (None, Some(question)) = (carry.answer, unanswered(task)) {
        let entry = unanswered_entry(&crate::clock::stamp(), question);
        text = append_section_entry(&text, "log", &entry);
    }
    if let Some(claimant) = claim {
        text = set_scalar(&text, "claimed-by", Some(&yaml_scalar(claimant)))?;
    } else if task.claimed_by.is_some() && !matches!(to, Status::Doing | Status::Blocked) {
        // Leaving the claimed states releases the claim (mw-tb6gdr9).
        text = remove_scalar(&text, "claimed-by")?;
    }
    // Terminal states silence the handoff (mw-e8hg2kt): the voice belongs
    // to whatever is up next, and left behind it becomes a handoff-stale
    // warning on an archived file — unfixable except by hand-edit.
    if matches!(to, Status::Done | Status::Dropped) && task.handoff.is_some() {
        text = remove_scalar(&text, "handoff")?;
    }

    let today = crate::clock::stamp();
    let mut entry = format!("{today} {}→{}", task.status.as_str(), to.as_str());
    let note = match (carry.director, carry.answer) {
        (Some(question), _) => Some(block_note(reason, question)),
        (_, Some(_)) => Some(ANSWERED.to_string()),
        _ => reason.map(str::to_string),
    };
    if let Some(note) = note {
        use std::fmt::Write as _;
        let _ = write!(entry, " — {note}");
    }
    if let Some(claimant) = claim {
        use std::fmt::Write as _;
        let _ = write!(entry, " — claimed by {claimant}");
    }
    let text = append_section_entry(&text, "log", &entry);
    // The reply, quoted beside the question it answers, by the session
    // that heard it.
    Ok(match (carry.answer, task.director_question.as_deref()) {
        (Some(answer), Some(question)) => {
            let comment = answer_comment(&today, question, answer);
            append_section_entry(&text, "comments", &comment)
        }
        _ => text,
    })
}

/// The live tasks that name the task just started, or that it names, with
/// no edge between them — what `lint` reports as `implicit-edge`, shown at
/// the moment a run is picked. Read after the write, from the parsed store
/// and no view; a store that cannot be read lists nothing, and the start
/// has happened either way.
fn unwired_around(root: &std::path::Path, id: &str) -> Vec<crate::unwired::Unwired> {
    crate::store::load_repo(root)
        .map(|store| crate::unwired::around(&store, id))
        .unwrap_or_default()
}
