//! `start`'s red-check: the task's verify, run before the status moves. A
//! verify already green at start cannot detect the work — the sister of
//! the needs-verify gate (absent vs present-but-vacuous). Advisory: a
//! warning is behaviour, no new surface. Split from `transition.rs`, which
//! keeps the status change.

/// mw-175bn4c: a verify already green at start cannot detect the work —
/// the sister of the needs-verify gate (absent vs present-but-
/// vacuous). Advisory by the mw-kkvs8zq precedent (a warning is behavior,
/// no new surface). Routing mirrors close (DESIGN §12b, mw-4aqmf0t):
/// native DSL runs untrusted (pure reads), DSL `run` needs trust or
/// store-only provenance, legacy shell needs the MW-E5 gate — every
/// skip is loud instead of silent.
pub(super) fn red_check(
    root: &std::path::Path,
    task_path: &std::path::Path,
    id: &str,
    verify: &str,
) -> Result<(), String> {
    use crate::verify_dsl::{classify, Classified, Predicate};
    use crate::verify_route::Stopped;
    let trusted = || crate::trust::env_trusted() || crate::trust::is_approved(root, id, verify);
    match classify(verify) {
        // A verify close would refuse is refused here too (mw-8e769q0):
        // starting work behind a gate that can never open is the
        // hand-flip's first step.
        Classified::Malformed(why) => {
            return Err(format!(
                "cannot start {id}: {} — fix it: meshwork set {id} --verify '<predicate>'",
                crate::verify_dsl::malformed_refusal(verify, &why)
            ));
        }
        Classified::Dsl(preds) => {
            let has_run = preds.iter().any(|p| matches!(p, Predicate::Run { .. }));
            if has_run && !trusted() && !store_only(root, task_path) {
                eprintln!(
                    "note: red-check skipped for {id} — run verify gated for \
                     this clone (approve at close, or MESHWORK_TRUST=1)"
                );
                return Ok(());
            }
            // A run this clone has no runner for cannot be red-checked
            // here; the work may still start, and another clone close it.
            if let Some(why) = crate::verify_route::unroutable(root, &preds) {
                eprintln!(
                    "note: red-check skipped for {id} \u{2014} {why}; it cannot close in this clone"
                );
                return Ok(());
            }
            // A check that ran nothing has seen nothing, and says so in
            // the words a `verify` is refused with: only a verify that was
            // evaluated and failed is one seen red.
            let ran_nothing =
                |why: &str| eprintln!("note: red-check ran nothing for {id} \u{2014} {why}");
            let plan = match crate::verify_exec::plan(root, &preds) {
                Ok(plan) => plan,
                Err(why) => {
                    ran_nothing(&why);
                    return Ok(());
                }
            };
            if has_run {
                announce(id, plan.clock());
            }
            let checked =
                crate::verify_exec::execute_planned(root, id, &preds, &plan, &mut |passed_over| {
                    eprintln!("note: {passed_over}");
                });
            match checked {
                Ok(_) => eprintln!(
                    "warning: red-check: {id}'s verify is already green — it \
                     cannot detect the work; tighten it, or close if the work \
                     is done"
                ),
                Err(Stopped::TimedOut(_, clock)) => timed_out(id, clock),
                Err(Stopped::Unrun(why)) => ran_nothing(&why),
                Err(Stopped::Failed(_)) => {}
            }
        }
        Classified::LegacyShell => {
            if !trusted() {
                eprintln!(
                    "note: red-check skipped for {id} — verify unapproved for this \
                     clone (approve at close, or MESHWORK_TRUST=1)"
                );
                return Ok(());
            }
            // The same wall clock and output cap as a DSL run
            // (mw-82thxwz): an unscoped `cargo test` compiled for minutes
            // in silence, and the agent hand-flipped the status.
            announce(id, crate::verify_exec::run_timeout());
            let argv = ["sh", "-c", verify].map(String::from);
            let outcome = crate::verify_exec::spawn_capped(
                root,
                &argv,
                crate::verify_exec::run_timeout(),
                crate::verify_exec::OUTPUT_CAP,
            );
            match outcome {
                Ok((status, _)) => match status.code().unwrap_or(-1) {
                    0 => eprintln!(
                        "warning: red-check: {id}'s verify is already green (exit 0) — \
                         it cannot detect the work; tighten it, or close if the work is \
                         done"
                    ),
                    127 => eprintln!(
                        "warning: red-check: {id}'s verify exits 127 under sh -c — \
                         close's shell won't have agent-shell functions; recast in \
                         grep/test/cargo"
                    ),
                    _ => {}
                },
                Err(crate::verify_exec::SpawnError::Timeout(clock)) => timed_out(id, clock),
                Err(e) => eprintln!("warning: red-check: could not run {id}'s verify: {e}"),
            }
        }
    }
    Ok(())
}

/// Said before a verify that may build runs, so a slow compile reads as
/// work in progress, never a hang. `clock` is the longest it may take:
/// the wall clock here, a runner's own where it has one.
fn announce(id: &str, clock: std::time::Duration) {
    eprintln!(
        "note: red-checking {id}'s verify — may build; up to {}s",
        clock.as_secs()
    );
}

/// A red-check that started and hit `clock`: a warning, and the start
/// still transitions — close runs the verify in full.
fn timed_out(id: &str, clock: std::time::Duration) {
    eprintln!(
        "warning: red-check: {id}'s verify did not finish within {}s — close \
         will run it in full; scope it (a test filter, a package) so it runs \
         fast",
        clock.as_secs()
    );
}

/// Advisory-tier provenance: true iff the task's history is store-only
/// (mw-egksvhm `Trusted`). `RodeAlong` and `Unknown` both read as "not free"
/// here — close's gate owns the full refusal wording.
fn store_only(root: &std::path::Path, task_path: &std::path::Path) -> bool {
    task_path.strip_prefix(root).is_ok_and(|rel| {
        matches!(
            crate::provenance::task_provenance(root, &rel.to_string_lossy()),
            crate::provenance::Provenance::Trusted
        )
    })
}
