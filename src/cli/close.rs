//! `meshwork close` (PLAN 0.7; MW-E2): run `verify:` from the repo root,
//! record the outcome + date in the log, close on a pass only. `--waive`
//! skips the check but is recorded — loud and queryable. Routing is
//! DESIGN §12b (mw-4aqmf0t): DSL native predicates execute ungated, DSL
//! `run` executes free only on store-only provenance (mw-egksvhm),
//! malformed DSL refuses before anything runs, and legacy shell — still
//! `sh -c` — sits behind the MW-E5 trust gate (mw-9rc4vs6).

use crate::edit::{append_section_entry, remove_scalar, set_scalar};
use crate::parse::{ParsedTask, Status};
use crate::write::yaml_scalar;

#[derive(clap::Args)]
#[command(after_help = crate::verify_dsl::GRAMMAR_HELP)]
pub(crate) struct CloseArgs {
    /// Task id (e.g. az-k7f3).
    id: String,
    /// Close without running verify; the reason lands in the `waived`
    /// column (`WHERE waived IS NOT NULL`).
    #[arg(long, value_name = "REASON")]
    waive: Option<String>,
    /// Show the verify text and record this clone's approval of it before
    /// running (approval is per-clone).
    #[arg(long)]
    approve: bool,
}

/// MW-E5 (DESIGN §12b): never hand untrusted task content to a shell.
/// Trusted = the `MESHWORK_TRUST=1` reviewed-checkout grant or a recorded
/// per-clone approval of exactly this (id, text); `--approve` records one
/// with the text on screen. Refusal is loud and names the approval step.
fn require_trusted(
    root: &std::path::Path,
    id: &str,
    verify: &str,
    approve: bool,
) -> Result<(), String> {
    if crate::trust::env_trusted() || crate::trust::is_approved(root, id, verify) {
        return Ok(());
    }
    if approve {
        println!("approving verify for {id} (this clone only):\n  verify: {verify}");
        crate::trust::record_approval(root, id, verify)
            .map_err(|e| format!("recording approval: {e}"))
    } else {
        Err(format!(
            "refusing unapproved verify for {id}\n  \
             verify: {verify}\n  \
             task files arrive via merge and are untrusted; review the \
             command, then:\n  \
             meshwork close {id} --approve   (records approval for this clone)\n  \
             reviewed checkouts (CI, gates) may grant MESHWORK_TRUST=1 instead{}",
            approvals_unread(root)
        ))
    }
}

/// The last line of a refusal in a clone whose approvals are not its own:
/// why none of them counted. Nothing for the clone's own file.
fn approvals_unread(root: &std::path::Path) -> String {
    crate::trust::foreign(root).map_or_else(String::new, |why| {
        format!("\n  {} approves nothing here: {why}", crate::trust::FILE)
    })
}

/// mw-ntn0t32: anchor the close to the repo moment — ` @ <short-sha>[+N]`
/// appended to the →done note (N = uncommitted paths). The closing commit
/// lands after close runs, so the sha names its parent; `show` recovers
/// the closing-commit set read-side via the id-in-subject convention.
/// Unborn HEAD degrades to omission — the anchor is a nicety (mw-3jwwh5d
/// precedent), never a failure.
fn head_anchor(root: &std::path::Path) -> String {
    let git = |args: &[&str]| -> Option<String> {
        let out = std::process::Command::new("git")
            .args(args)
            .current_dir(root)
            .output()
            .ok()?;
        out.status
            .success()
            .then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
    };
    let Some(sha) = git(&["rev-parse", "--short", "HEAD"]) else {
        return String::new();
    };
    // Every file, never one line per untracked directory.
    let dirty =
        git(&["status", "--porcelain", "--untracked-files=all"]).map_or(0, |s| s.lines().count());
    if dirty > 0 {
        format!(" @ {sha}+{dirty}")
    } else {
        format!(" @ {sha}")
    }
}

/// Actually closing releases the claim and strips the handoff — the
/// voice belongs to whatever is up next (mw-e8hg2kt). A failed verify
/// keeps both: the task is still someone's claimed work (mw-tb6gdr9),
/// still handing itself off.
fn scrub_on_close(task: &crate::parse::Task, text: &str, today: &str) -> Result<String, String> {
    use super::director_question::{unanswered_entry, REASON};
    let text = if task.claimed_by.is_some() {
        remove_scalar(text, "claimed-by")?
    } else {
        text.to_string()
    };
    // A question held for the director is state, and a closed task holds
    // none: it goes, the log says it went unanswered, and a reason that
    // only named it goes with it.
    let text = if let Some(question) = task.director_question.as_deref() {
        let text = remove_scalar(&text, "director-question")?;
        let text = if task.blocked_reason.as_deref() == Some(REASON) {
            set_scalar(&text, "blocked-reason", None)?
        } else {
            text
        };
        append_section_entry(&text, "log", &unanswered_entry(today, question))
    } else {
        text
    };
    if task.handoff.is_some() {
        remove_scalar(&text, "handoff")
    } else {
        Ok(text)
    }
}

/// The `--waive` path: no verify runs (so no trust gate), the reason is
/// recorded loud and queryable (MW-E2), the anchor still lands.
#[allow(clippy::too_many_arguments)]
fn close_waived(
    path: &std::path::Path,
    root: &std::path::Path,
    id: &str,
    reason: &str,
    text: &str,
    today: &str,
    task: &crate::parse::Task,
    json: bool,
) -> Result<(), String> {
    let from = task.status.as_str();
    let author = super::session::author()?;
    let out = set_scalar(text, "status", Some("done"))?;
    let out = set_scalar(&out, "waived", Some(&yaml_scalar(reason)))?;
    let out = append_section_entry(
        &out,
        "log",
        &format!(
            "{today} {from}→done — waived: {reason}{}",
            head_anchor(root)
        ),
    );
    crate::store_lock::write(path, &out).map_err(|e| e.to_string())?;
    crate::store::relocate_for_status(path, true).map_err(|e| e.to_string())?;
    let afterword = Afterword::read(root, task, author.as_deref());
    if json {
        let mut data = serde_json::json!({ "id": id, "closed": true, "waived": reason });
        afterword.into_json(&mut data);
        crate::cli::emit_json("close", &data);
    } else {
        println!("{id} {from}→done (waived: {reason})");
        afterword.print();
    }
    Ok(())
}

/// What a close that happened says under its transition line: what it
/// leaves behind, then the session's tally.
struct Afterword {
    /// The question for the director the task held as it closed.
    unanswered: Option<String>,
    leaves: super::close_leaves::Leaves,
    tally: Option<super::session::Tally>,
}

impl Afterword {
    /// Note the close for the session, then read what follows from it.
    fn read(root: &std::path::Path, task: &crate::parse::Task, author: Option<&str>) -> Self {
        super::session::record(root, author, super::session::Act::Closed, &[&task.id]);
        Self {
            unanswered: super::director_question::unanswered(task).map(str::to_string),
            leaves: super::close_leaves::gather(task),
            tally: super::session::Tally::read(root, author),
        }
    }

    fn print(&self) {
        if let Some(question) = &self.unanswered {
            super::director_question::print_unanswered(question);
        }
        self.leaves.print();
        if let Some(tally) = &self.tally {
            println!("{}", tally.line());
        }
    }

    fn into_json(self, data: &mut serde_json::Value) {
        if let Some(question) = self.unanswered {
            data["director_question_unanswered"] = question.into();
        }
        data["leaves"] = self.leaves.json();
        data["session"] = super::session::tally_json(self.tally.as_ref());
    }
}

/// A live task as `close` may act on it: parsed, its file, and the file's
/// text, all from one moment.
struct Live {
    task: Box<crate::parse::Task>,
    path: std::path::PathBuf,
    text: String,
}

impl Live {
    /// # Errors
    /// The task is missing, invalid, already terminal, or in a bundle.
    fn read(tasks_dir: &std::path::Path, id: &str) -> Result<Self, String> {
        let Some(located) = crate::archive::locate(tasks_dir, id) else {
            return Err(format!("{id} not found in {}", tasks_dir.display()));
        };
        let task = match located.parse() {
            ParsedTask::Valid(t) => t,
            ParsedTask::Invalid(inv) => {
                return Err(format!(
                    "{id} is invalid ({}) — repair before closing",
                    inv.error
                ))
            }
        };
        if !matches!(task.status, Status::Open | Status::Doing | Status::Blocked) {
            return Err(format!(
                "cannot close {id}: status is {}",
                task.status.as_str()
            ));
        }
        // A live task never belongs in a bundle; if one is there, the move
        // out is a repair, not a close.
        let path = located.require_single("close")?.to_path_buf();
        let text = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
        Ok(Self { task, path, text })
    }
}

/// A waive reason lands in `waived:` and on a log line, so it is one line
/// of real text, checked before anything is written: no control
/// character, not empty, and not the template (mw-xb9prd6).
fn check_waive_reason(id: &str, reason: &str) -> Result<(), String> {
    crate::cli::reject_controls("reason", reason, false)?;
    if reason.trim().is_empty() {
        return Err(format!(
            "cannot waive {id}: --waive is empty — it takes the reason the check cannot exist"
        ));
    }
    if reason
        .find('<')
        .is_some_and(|open| reason[open..].contains('>'))
    {
        return Err(format!(
            "refusing to waive {id}: the reason carries a placeholder (`<…>`) — write the \
             real reason the check cannot exist"
        ));
    }
    Ok(())
}

pub(crate) fn run(args: &CloseArgs, json: bool) -> Result<(), String> {
    let root = crate::cli::require_store_root()?;
    let tasks_dir = root.join("docs").join("meshwork");
    let Live { task, path, text } = Live::read(&tasks_dir, &args.id)?;

    let today = crate::clock::stamp();

    if let Some(reason) = &args.waive {
        check_waive_reason(&args.id, reason)?;
        crate::store::refuse_occupied(&path, true, &args.id)?;
        let out = scrub_on_close(&task, &text, &today)?;
        return close_waived(&path, &root, &args.id, reason, &out, &today, &task, json);
    }

    let Some(verify) = &task.verify else {
        return Err(format!(
            "{} has no verify: — a task without a machine check closes only \
             with --waive \"<reason>\"",
            args.id
        ));
    };

    // Asked before the verify runs: a close that cannot land is not worth
    // minutes of it.
    crate::store::refuse_occupied(&path, true, &args.id)?;
    // The verify runs outside the store's lock: it may take minutes and
    // may itself call a verb.
    crate::store_lock::release();
    let verdict = routed_verdict(&root, &path, &args.id, verify, args.approve, json);
    crate::store_lock::hold(&root)?;
    let verdict = verdict?;

    // The verify ran for up to its whole wall clock, and other sessions
    // wrote to the task meanwhile: the edit goes onto the file as it is now.
    let Live { task, path, text } = Live::read(&tasks_dir, &args.id)?;
    let from = task.status.as_str();
    let verify = task.verify.as_deref().unwrap_or(verify.as_str());

    match verdict {
        Ok(ran) => {
            // A pass with a `run` off the machine says where; one that ran
            // here keeps the line it has always had.
            let elsewhere = ran.elsewhere();
            let on = elsewhere
                .as_ref()
                .map_or_else(String::new, |on| format!(" {on}"));
            uncommitted_notice(&root, &args.id, verify);
            let author = super::session::author()?;
            let out = scrub_on_close(&task, &text, &today)?;
            let out = set_scalar(&out, "status", Some("done"))?;
            let out = append_section_entry(
                &out,
                "log",
                &format!(
                    "{today} {from}→done — verify exit 0{}{on}",
                    head_anchor(&root)
                ),
            );
            crate::store_lock::write(&path, &out).map_err(|e| e.to_string())?;
            crate::store::relocate_for_status(&path, true).map_err(|e| e.to_string())?;
            let afterword = Afterword::read(&root, &task, author.as_deref());
            if json {
                let mut data =
                    serde_json::json!({ "id": args.id, "closed": true, "verify_exit": 0 });
                if let Some(on) = &elsewhere {
                    data["ran"] = serde_json::json!(on);
                }
                afterword.into_json(&mut data);
                crate::cli::emit_json("close", &data);
            } else {
                println!("{} {from}→done (verify exit 0)", args.id);
                if let Some(on) = &elsewhere {
                    println!("ran {on}");
                }
                afterword.print();
            }
            Ok(())
        }
        Err((note, stays)) => {
            // Record the attempt (MW-E2), close nothing.
            let out =
                append_section_entry(&text, "log", &format!("{today} close attempt — {note}"));
            crate::store_lock::write(&path, &out).map_err(|e| e.to_string())?;
            super::session::note_write(&args.id);
            Err(format!("{} stays {from}: {stays}", args.id))
        }
    }
}

/// mw-bzzq8yc: a `run` verify that passed on an uncommitted tree vouches
/// for nothing beyond its own scope — two tasks closed on a red gate that
/// way. Name the code paths only this verify has seen (store files are
/// not code; a clean tree, or a verify that runs nothing, says nothing).
/// Advisory: the close proceeds. Any git failure reads as nothing to say.
fn uncommitted_notice(root: &std::path::Path, id: &str, verify: &str) {
    let runs = matches!(
        crate::verify_dsl::classify(verify),
        crate::verify_dsl::Classified::Dsl(preds)
            if preds.iter().any(|p| matches!(p, crate::verify_dsl::Predicate::Run { .. }))
    );
    if !runs {
        return;
    }
    let Ok(out) = std::process::Command::new("git")
        .args(["status", "--porcelain"])
        .current_dir(root)
        .output()
    else {
        return;
    };
    if !out.status.success() {
        return;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let dirty: Vec<&str> = text
        .lines()
        .filter_map(|l| l.get(3..))
        .map(|p| p.rsplit(" -> ").next().unwrap_or(p).trim_matches('"'))
        .filter(|p| !p.starts_with("docs/meshwork/"))
        .collect();
    if dirty.is_empty() {
        return;
    }
    let named: Vec<&str> = dirty.iter().take(5).copied().collect();
    let more = dirty.len().saturating_sub(5);
    let rest = if more > 0 {
        format!(" (+{more})")
    } else {
        String::new()
    };
    eprintln!(
        "note: {id} closes against an uncommitted tree \u{2014} this close checked nothing \
         but its verify on: {}{rest}",
        named.join(", ")
    );
}

/// A verify outcome: `Ok` closes, and says where its `run`s executed;
/// `Err` is (log note, stays-open reason).
pub(crate) type Verdict = Result<crate::verify_route::Ran, (String, String)>;

/// DESIGN §12b gate routing (mw-4aqmf0t), shared by close and the verify
/// dry-run (mw-dx4pndb): the shape decides the gate. Native predicates
/// load no code and run free; `run` runs free only on store-only
/// provenance; malformed refuses before any gate; legacy shell keeps the
/// full MW-E5 gate. The caller decides what a verdict means; this decides
/// whether anything runs at all.
pub(crate) fn routed_verdict(
    root: &std::path::Path,
    task_path: &std::path::Path,
    id: &str,
    verify: &str,
    approve: bool,
    json: bool,
) -> Result<Verdict, String> {
    match crate::verify_dsl::classify(verify) {
        crate::verify_dsl::Classified::Malformed(why) => {
            // Never runs, never gate-prompts: approving garbage is not a
            // reviewable act, and a downgrade to shell reopens the hole.
            Err(format!(
                "refusing malformed verify for {id}: {why}\n  verify: {verify}\n  \
                 keyword-led text never runs as shell — fix it: \
                 meshwork set {id} --verify '<predicate>'"
            ))
        }
        crate::verify_dsl::Classified::Dsl(preds) => {
            if preds
                .iter()
                .any(|p| matches!(p, crate::verify_dsl::Predicate::Run { .. }))
            {
                gate_run(root, task_path, id, verify, approve)?;
            }
            // A runner passed over as down is said as it happens: the run
            // that follows may take minutes.
            let verdict = crate::verify_exec::execute(root, id, &preds, &mut |passed_over| {
                eprintln!("note: {passed_over}");
            });
            if verdict.is_err() {
                list_live_children(root, id, &preds);
            }
            Ok(verdict.map_err(|why| {
                (
                    "verify failed (dsl)".to_string(),
                    format!("verify failed — {why}"),
                )
            }))
        }
        crate::verify_dsl::Classified::LegacyShell => {
            require_trusted(root, id, verify, approve)?;
            run_shell(root, verify, json)
        }
    }
}

/// Under a refused verify that carries `children done`: the children
/// still live — id, status, title — so the refusal answers the question
/// it raises and nobody re-runs a query to see which child held it.
fn list_live_children(root: &std::path::Path, id: &str, preds: &[crate::verify_dsl::Predicate]) {
    use crate::verify_dsl::Predicate;
    if !preds.iter().any(|p| matches!(p, Predicate::ChildrenDone)) {
        return;
    }
    let Ok(kids) = crate::verify_exec::children(root, id) else {
        return;
    };
    if kids.live.is_empty() {
        return;
    }
    let cap = super::query::LISTING_CAP;
    eprintln!(
        "live children of {id} ({} of {}):",
        kids.live.len(),
        kids.total
    );
    for (child, status, title) in kids.live.iter().take(cap) {
        eprintln!("  {child}  {status}  {}", crate::cli::sanitize(title));
    }
    if kids.live.len() > cap {
        eprintln!(
            "  … and {} more (tree {id} lists them)",
            kids.live.len() - cap
        );
    }
}

/// Legacy shell execution, `sh -c` from the repo root — verify commands
/// are written repo-relative. The outer error is "could not run at all";
/// the inner `Verdict` is what the run said.
fn run_shell(root: &std::path::Path, verify: &str, json: bool) -> Result<Verdict, String> {
    // The same wall clock, output cap and env scrub as a DSL run and as
    // start's red-check of this very text: a hang dies at the clock and
    // the close stays open, a flood is cut, the caller's env stays out.
    let argv = ["sh", "-c", verify].map(String::from);
    let timeout = crate::verify_exec::run_timeout();
    let (status, out) = match crate::verify_exec::spawn_capped(
        root,
        &argv,
        timeout,
        crate::verify_exec::OUTPUT_CAP,
    ) {
        Ok(ran) => ran,
        Err(crate::verify_exec::SpawnError::Timeout(_)) => {
            let secs = timeout.as_secs();
            return Ok(Err((
                format!("verify did not finish within {secs}s"),
                format!("verify did not finish within {secs}s (`{verify}`)"),
            )));
        }
        Err(e) => return Err(format!("running verify: {e}")),
    };
    let exit = status.code().unwrap_or(-1);
    if !json {
        print!("{out}");
    }
    if exit == 0 {
        Ok(Ok(crate::verify_route::Ran::default()))
    } else {
        Ok(Err((
            format!("verify exit {exit}"),
            format!("verify exit {exit} (`{verify}`)"),
        )))
    }
}

/// Gate one DSL `run` (DESIGN §12b, mw-4aqmf0t): env trust and recorded
/// approvals short-circuit; otherwise store-only provenance runs free —
/// the frictionless test-backed close is the point of the DSL — while a
/// ride-along or unanswerable history gates exactly like legacy shell,
/// the refusal naming the arrival to review.
fn gate_run(
    root: &std::path::Path,
    task_path: &std::path::Path,
    id: &str,
    verify: &str,
    approve: bool,
) -> Result<(), String> {
    if crate::trust::env_trusted() || crate::trust::is_approved(root, id, verify) {
        return Ok(());
    }
    let rel = task_path
        .strip_prefix(root)
        .map(|p| p.to_string_lossy().into_owned())
        .map_err(|_| format!("task file {} escapes the repo root", task_path.display()))?;
    let why = match crate::provenance::task_provenance(root, &rel) {
        crate::provenance::Provenance::Trusted => return Ok(()),
        crate::provenance::Provenance::RodeAlong { arrival, path } => format!(
            "the task arrived with non-store content: {arrival} carried `{path}` \
             (a ride-along) — a task must never self-verify against \
             code that arrived with it"
        ),
        crate::provenance::Provenance::Unknown { why } => {
            format!("git cannot vouch for the task's history ({why}) — gating, never trusting")
        }
    };
    if approve {
        println!("approving verify for {id} (this clone only):\n  verify: {verify}");
        crate::trust::record_approval(root, id, verify)
            .map_err(|e| format!("recording approval: {e}"))
    } else {
        Err(format!(
            "refusing run verify for {id}\n  verify: {verify}\n  {why}\n  \
             review the named arrival, then: meshwork close {id} --approve\n  \
             reviewed checkouts (CI, gates) may grant MESHWORK_TRUST=1 instead{}",
            approvals_unread(root)
        ))
    }
}
