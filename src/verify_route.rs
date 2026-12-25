//! Where a `run` executes (DESIGN §12b Runners, MW-E7). Every `run` of a
//! verify is matched to the runners that satisfy it before anything is
//! spawned, so a verify with one `run` no runner satisfies spawns nothing
//! at all. A `run` is then offered to those runners in the clone's order,
//! the machine last, until one is up. On the machine it is spawned as it
//! always was. Elsewhere it is handed to the runner's command, which the
//! clone named in its own gitignored file: first `<command…> describe`,
//! then `<command…> run <argv…>`, judged by its exit and output exactly as
//! a run here is. The binary opens no socket; the command does.
//!
//! Up means the runner answered `describe`. One whose command cannot be
//! started, or whose `describe` fails or passes its clock, is down and is
//! passed over for the next. One that answers with a description the
//! clone's file does not record is refused, and nothing is passed over
//! for it: a wrong record is to be seen, never routed around. Once a
//! `run` has started on a runner its verdict is final — a test that fails
//! on one box and passes on the next is not a pass.

use crate::runner::{self, Description, Runner};
use crate::verify_dsl::Predicate;
use crate::verify_exec::{
    output_tail, run_timeout, spawn_capped, spawn_streams, SpawnError, OUTPUT_CAP,
};
use std::path::Path;
use std::time::Duration;

/// The longest a runner is given to say what it is.
const DESCRIBE_TIMEOUT: Duration = Duration::from_mins(1);

/// A description is one short line; anything past this is not one.
const DESCRIBE_CAP: usize = 4096;

/// The runners each predicate of a verify may go to, in the order they
/// are tried: at least one for every `run`, none for a predicate that
/// spawns nothing.
pub struct Plan(Vec<Vec<Runner>>);

impl Plan {
    /// Match every `run` to the runners that satisfy it. A verify with no
    /// `run` reads no file, so the clone's runners never stand between a
    /// native predicate and its answer.
    ///
    /// # Errors
    /// The clone's file is not whole, or some `run` is satisfied by no
    /// runner — the need and every runner the clone has.
    pub fn of(root: &Path, preds: &[Predicate]) -> Result<Self, String> {
        let only = std::env::var(runner::ONLY_ENV)
            .ok()
            .map(|name| name.trim().to_string())
            .filter(|name| !name.is_empty());
        Self::held_to(root, preds, only.as_deref())
    }

    /// As [`Plan::of`], held to the one runner `only` names, or to none:
    /// the variable that narrows a session's route is not read.
    ///
    /// # Errors
    /// As [`Plan::of`].
    pub fn held_to(root: &Path, preds: &[Predicate], only: Option<&str>) -> Result<Self, String> {
        if !preds.iter().any(|p| matches!(p, Predicate::Run { .. })) {
            return Ok(Self(vec![Vec::new(); preds.len()]));
        }
        let runners = runner::load(root)?;
        preds
            .iter()
            .map(|p| match p {
                Predicate::Run { on, .. } => runner::candidates(&runners, on.as_ref(), only)
                    .map(|found| found.into_iter().cloned().collect())
                    .map_err(|e| format!("{p}: {e} \u{2014} nothing was run")),
                _ => Ok(Vec::new()),
            })
            .collect::<Result<Vec<_>, _>>()
            .map(Self)
    }

    /// The runners of each predicate, in the predicates' order.
    pub fn candidates(&self) -> impl Iterator<Item = &[Runner]> {
        self.0.iter().map(Vec::as_slice)
    }

    /// The longest one `run` of the verify may take: the longest clock
    /// among the runners it may go to, each runner's own where it has one.
    #[must_use]
    pub fn clock(&self) -> Duration {
        self.0
            .iter()
            .flatten()
            .map(|runner| runner.timeout.unwrap_or_else(run_timeout))
            .max()
            .unwrap_or_else(run_timeout)
    }
}

/// How a verify that did not pass ended. The three read alike in a
/// refusal and are not alike to `start`, whose red-check is there to see
/// the verify fail: only the last has seen anything.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stopped {
    /// Nothing was run: no runner that satisfies a `run` is up, one
    /// answered with a description the clone does not record, the verify
    /// was refused before its first predicate, or a command did not start.
    Unrun(String),
    /// A `run` started and passed its clock, which is given.
    TimedOut(String, Duration),
    /// A predicate was evaluated and did not hold: a `run` that started
    /// and failed, or a native predicate.
    Failed(String),
}

impl Stopped {
    /// The same ending, its words rewritten.
    #[must_use]
    pub fn map(self, words: impl FnOnce(String) -> String) -> Self {
        match self {
            Self::Unrun(why) => Self::Unrun(words(why)),
            Self::TimedOut(why, clock) => Self::TimedOut(words(why), clock),
            Self::Failed(why) => Self::Failed(words(why)),
        }
    }
}

impl std::fmt::Display for Stopped {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unrun(why) | Self::TimedOut(why, _) | Self::Failed(why) => f.write_str(why),
        }
    }
}

/// A predicate's own refusal is a predicate that did not hold.
impl From<String> for Stopped {
    fn from(why: String) -> Self {
        Self::Failed(why)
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

/// Where the `run`s of a verify executed, and which runners were found
/// down on the way.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Ran {
    /// Each runner a `run` ran on, once, in the order it first ran.
    on: Vec<Runner>,
    /// Each runner found down, with why: one found down is not asked
    /// again by a later `run` of the same verify.
    down: Vec<(String, String)>,
}

impl Ran {
    fn note(&mut self, runner: &Runner) {
        if !self.on.iter().any(|r| r.name == runner.name) {
            self.on.push(runner.clone());
        }
    }

    fn why_down(&self, runner: &Runner) -> Option<&str> {
        self.down
            .iter()
            .find(|(name, _)| *name == runner.name)
            .map(|(_, why)| why.as_str())
    }

    /// `on <name> (<description>)`, each runner in order, when any `run`
    /// left the machine. A verify that ran here alone, or ran nothing,
    /// has nothing to say.
    #[must_use]
    pub fn elsewhere(&self) -> Option<String> {
        if self.on.iter().all(Runner::is_here) {
            return None;
        }
        let places: Vec<String> = self.on.iter().map(place).collect();
        Some(format!("on {}", places.join(", ")))
    }
}

fn place(runner: &Runner) -> String {
    format!("{} ({})", runner.name, runner.description)
}

/// Run one argv on the first of its runners that is up, and return its
/// output. Each runner passed over as down is told to `note` as it
/// happens, since the `run` that follows may take minutes.
///
/// # Errors
/// Nothing was run: no runner that satisfies the `run` is up — each one,
/// and why — or a runner answered with a description the clone's file
/// does not record. Or the run, once started, exited non-zero or passed
/// its clock.
pub fn run(
    root: &Path,
    candidates: &[Runner],
    argv: &[String],
    ran: &mut Ran,
    note: &mut dyn FnMut(&str),
) -> Result<String, Stopped> {
    for (at, runner) in candidates.iter().enumerate() {
        if ran.why_down(runner).is_some() {
            continue;
        }
        if !runner.is_here() {
            match describe(root, runner) {
                Answer::Up => {}
                Answer::Refused(why) => return Err(Stopped::Unrun(why)),
                Answer::Down(why) => {
                    // Said only where there is a next to pass it over
                    // for; with none, the refusal below names it.
                    let next = candidates[at + 1..]
                        .iter()
                        .find(|next| ran.why_down(next).is_none());
                    if let Some(next) = next {
                        note(&format!(
                            "{} is down ({why}) \u{2014} passed over for {}",
                            runner.name, next.name
                        ));
                    }
                    ran.down.push((runner.name.clone(), why));
                    continue;
                }
            }
        }
        let out = if runner.is_here() {
            started(root, argv, run_timeout())?
        } else {
            let mut call = command(root, runner);
            call.push("run".to_string());
            call.extend(argv.iter().cloned());
            let clock = runner.timeout.unwrap_or_else(run_timeout);
            started(root, &call, clock).map_err(|stopped| {
                stopped.map(|why| {
                    format!(
                        "on {}: {why} \u{2014} a run that started on a runner is not tried on \
                         another",
                        place(runner)
                    )
                })
            })?
        };
        ran.note(runner);
        return Ok(out);
    }
    let tried: Vec<String> = candidates
        .iter()
        .filter_map(|r| ran.why_down(r).map(|why| format!("{}: {why}", r.name)))
        .collect();
    Err(Stopped::Unrun(format!(
        "no runner that satisfies it is up \u{2014} {} \u{2014} nothing was run",
        tried.join("; ")
    )))
}

/// Spawn one call under its clock and say how it ended, in the words
/// [`crate::verify_exec::run_argv`] gives a failure.
fn started(root: &Path, call: &[String], clock: Duration) -> Result<String, Stopped> {
    match spawn_capped(root, call, clock, OUTPUT_CAP) {
        Ok((status, out)) if status.success() => Ok(out),
        Ok((status, out)) => Err(Stopped::Failed(format!(
            "{status}; output tail: {}",
            output_tail(&out)
        ))),
        Err(SpawnError::Timeout(clock)) => Err(Stopped::TimedOut(
            SpawnError::Timeout(clock).to_string(),
            clock,
        )),
        Err(unstarted) => Err(Stopped::Unrun(unstarted.to_string())),
    }
}

/// What a runner said when it was asked what it is.
enum Answer {
    /// The description the clone's file records.
    Up,
    /// No answer: the command could not be started, failed, or passed its
    /// clock. The next runner is tried.
    Down(String),
    /// An answer that is not the clone's record. The verify is refused: a
    /// box upgraded under its record stops closing work until the record
    /// is corrected.
    Refused(String),
}

/// Ask a runner what it is, and hold the answer to the clone's record.
fn describe(root: &Path, runner: &Runner) -> Answer {
    let name = &runner.name;
    let mut call = command(root, runner);
    call.push("describe".to_string());
    let clock = DESCRIBE_TIMEOUT.min(runner.timeout.unwrap_or_else(run_timeout));
    let (status, said, errors) = match spawn_streams(root, &call, clock, DESCRIBE_CAP) {
        Ok(answered) => answered,
        Err(e) => return Answer::Down(e.to_string()),
    };
    if !status.success() {
        return Answer::Down(format!(
            "{status}; output tail: {}",
            output_tail(&format!("{said}{errors}")).trim_end()
        ));
    }
    let said = said.trim();
    let Ok(stated) = Description::parse(said) else {
        let first: String = said.lines().next().unwrap_or("").chars().take(80).collect();
        return Answer::Refused(format!(
            "{name} did not describe itself: it printed {first:?}, which is not \
             <platform>-<arch>-<version> \u{2014} nothing was run"
        ));
    };
    if stated.to_string() != runner.description.to_string() {
        return Answer::Refused(format!(
            "{name} describes itself as {stated}, and this clone's record says {} \u{2014} \
             nothing was run; correct docs/meshwork/.cache/runners.toml if the box has changed",
            runner.description
        ));
    }
    Answer::Up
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
