//! Where a `run` executes (DESIGN §12b Runners, MW-E7). Every `run` of a
//! verify is matched to a runner before anything is spawned, so a verify
//! with one `run` no runner satisfies spawns nothing at all. A `run` that
//! goes to the machine is spawned as it always was. One that goes
//! elsewhere is handed to the runner's command, which the clone named in
//! its own gitignored file: first `<command…> describe`, whose answer
//! must be the description the file records, then `<command…> run
//! <argv…>`, judged by its exit and output exactly as a run here is. The
//! binary opens no socket; the command does. A runner that cannot be
//! reached, fails or passes its timeout fails the verify, and no other
//! runner is tried: a box that is down never becomes a build here.

use crate::runner::{self, Description, Runner};
use crate::verify_dsl::Predicate;
use crate::verify_exec::{output_tail, run_argv, run_timeout, spawn_streams, OUTPUT_CAP};
use std::path::Path;
use std::time::Duration;

/// The longest a runner is given to say what it is.
const DESCRIBE_TIMEOUT: Duration = Duration::from_mins(1);

/// A description is one short line; anything past this is not one.
const DESCRIBE_CAP: usize = 4096;

/// The runner each predicate of a verify goes to: one for every `run`,
/// none for a predicate that spawns nothing.
pub struct Plan(Vec<Option<Runner>>);

impl Plan {
    /// Match every `run` to a runner. A verify with no `run` reads no
    /// file, so the clone's runners never stand between a native
    /// predicate and its answer.
    ///
    /// # Errors
    /// The clone's file is not whole, or some `run` is satisfied by no
    /// runner — the need and every runner the clone has.
    pub fn of(root: &Path, preds: &[Predicate]) -> Result<Self, String> {
        if !preds.iter().any(|p| matches!(p, Predicate::Run { .. })) {
            return Ok(Self(vec![None; preds.len()]));
        }
        let runners = runner::load(root)?;
        let only = std::env::var(runner::ONLY_ENV)
            .ok()
            .map(|name| name.trim().to_string())
            .filter(|name| !name.is_empty());
        preds
            .iter()
            .map(|p| match p {
                Predicate::Run { on, .. } => runner::choose(&runners, on.as_ref(), only.as_deref())
                    .map(|runner| Some(runner.clone()))
                    .map_err(|e| format!("{p}: {e} \u{2014} nothing was run")),
                _ => Ok(None),
            })
            .collect::<Result<Vec<_>, _>>()
            .map(Self)
    }

    /// The runner of each predicate, in the predicates' order.
    pub fn runners(&self) -> impl Iterator<Item = Option<&Runner>> {
        self.0.iter().map(Option::as_ref)
    }
}

/// Why a verify cannot run among these runners: the first `run` none of
/// them satisfies, as the refusal a close would give. `None` when every
/// `run` has somewhere to go. Nothing narrows the choice here: the
/// question is what the clone has, not what one command was held to.
#[must_use]
pub fn unroutable_among(runners: &[Runner], preds: &[Predicate]) -> Option<String> {
    preds.iter().find_map(|p| match p {
        Predicate::Run { on, .. } => runner::choose(runners, on.as_ref(), None).err(),
        _ => None,
    })
}

/// Why a verify cannot run in this clone — what `start`, `add` and `set`
/// say before a close would. A clone's file that is not whole is a reason
/// for every `run`.
#[must_use]
pub fn unroutable(root: &Path, preds: &[Predicate]) -> Option<String> {
    if !preds.iter().any(|p| matches!(p, Predicate::Run { .. })) {
        return None;
    }
    match runner::load(root) {
        Ok(runners) => unroutable_among(&runners, preds),
        Err(why) => Some(why),
    }
}

/// Where the `run`s of a verify executed: each runner once, in the order
/// it first ran.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Ran(Vec<Runner>);

impl Ran {
    /// A `run` passed on this runner.
    pub fn note(&mut self, runner: &Runner) {
        if !self.0.iter().any(|r| r.name == runner.name) {
            self.0.push(runner.clone());
        }
    }

    /// `on <name> (<description>)`, each runner in order, when any `run`
    /// left the machine. A verify that ran here alone, or ran nothing,
    /// has nothing to say.
    #[must_use]
    pub fn elsewhere(&self) -> Option<String> {
        if self.0.iter().all(Runner::is_here) {
            return None;
        }
        let places: Vec<String> = self.0.iter().map(place).collect();
        Some(format!("on {}", places.join(", ")))
    }
}

fn place(runner: &Runner) -> String {
    format!("{} ({})", runner.name, runner.description)
}

/// Run one argv where the plan sent it, and return its output.
///
/// # Errors
/// The run exited non-zero, timed out or could not be spawned; or, off
/// the machine, the runner did not describe itself as the clone's file
/// records it.
pub fn run(root: &Path, runner: &Runner, argv: &[String]) -> Result<String, String> {
    if runner.is_here() {
        return run_argv(root, argv, run_timeout(), OUTPUT_CAP);
    }
    describe(root, runner)?;
    let mut call = command(root, runner);
    call.push("run".to_string());
    call.extend(argv.iter().cloned());
    let clock = runner.timeout.unwrap_or_else(run_timeout);
    run_argv(root, &call, clock, OUTPUT_CAP).map_err(|e| {
        format!(
            "on {}: {e} \u{2014} no other runner is tried",
            place(runner)
        )
    })
}

/// Ask a runner what it is, and hold the answer to the clone's record: a
/// box upgraded under its record stops closing work until the record is
/// corrected.
fn describe(root: &Path, runner: &Runner) -> Result<(), String> {
    let name = &runner.name;
    let silent = |why: String| {
        format!(
            "{name} did not describe itself: {why} \u{2014} nothing was run, and no other \
             runner is tried"
        )
    };
    let mut call = command(root, runner);
    call.push("describe".to_string());
    let clock = DESCRIBE_TIMEOUT.min(runner.timeout.unwrap_or_else(run_timeout));
    let (status, said, errors) =
        spawn_streams(root, &call, clock, DESCRIBE_CAP).map_err(|e| silent(e.to_string()))?;
    if !status.success() {
        return Err(silent(format!(
            "{status}; output tail: {}",
            output_tail(&format!("{said}{errors}")).trim_end()
        )));
    }
    let said = said.trim();
    let Ok(stated) = Description::parse(said) else {
        let first: String = said.lines().next().unwrap_or("").chars().take(80).collect();
        return Err(silent(format!(
            "it printed {first:?}, which is not <platform>-<arch>-<version>"
        )));
    };
    if stated.to_string() != runner.description.to_string() {
        return Err(format!(
            "{name} describes itself as {stated}, and this clone's record says {} \u{2014} \
             nothing was run; correct docs/meshwork/.cache/runners.toml if the box has changed",
            runner.description
        ));
    }
    Ok(())
}

/// The runner's command as it is spawned. A program named by a relative
/// path is joined to the repo root, the directory it starts from: what a
/// relative program means beside a working directory is not promised.
fn command(root: &Path, runner: &Runner) -> Vec<String> {
    let mut call = runner.command.clone();
    if let Some(program) = call.first_mut() {
        if program.contains('/') && !Path::new(program.as_str()).is_absolute() {
            *program = root.join(program.as_str()).to_string_lossy().into_owned();
        }
    }
    call
}
