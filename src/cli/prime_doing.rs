//! The work other sessions started and have not closed, as `prime` names
//! it ahead of `next →`: every `doing` task carrying a claim this session
//! does not hold. A claim under a day old may be a session still running
//! beside this one: those are one line of ids that says to leave them. An
//! older one is work that was left: those are rows under the line that
//! says to finish or release them. The weather describes the same tasks;
//! this block is the instruction, placed where a session is about to take
//! something else. Nothing here reads the store or prints.

use super::prime_render::LINE_CLAMP;
use crate::parse::{Status, Task};
use crate::write::clamp_bytes;

/// Rows, or ids, shown before the rest becomes a count.
pub(super) const ROWS: usize = 5;
/// What the remainder line names: every `doing` task with its claim.
const LIST_SQL: &str = "SELECT id, claimed_by, title FROM tasks WHERE status = 'doing'";
/// How long a session run beside this one may last: no session outlives a
/// day (director ruling 2026-12-06), so a claim younger than this may be
/// held by one still running and an older claim is not.
const PARALLEL_HOURS: i64 = 24;

/// A `doing` task claimed outside this session.
pub(super) struct Started<'a> {
    id: &'a str,
    title: &'a str,
    claimed_by: &'a str,
    /// The date on the claim's log line, as written.
    since: Option<String>,
    age_days: Option<i64>,
    /// Whole hours since the claim. A date with no time is read as
    /// midnight UTC.
    age_hours: Option<i64>,
}

impl Started<'_> {
    /// Young enough that the session holding it may still be running. A
    /// claim with no dated transition was not made by `start`, so no
    /// running session made it.
    fn may_be_running(&self) -> bool {
        self.age_hours.is_some_and(|h| h < PARALLEL_HOURS)
    }

    /// The claim's age as the block shows it: hours while a session may
    /// hold it and its stamp carries a time, days otherwise.
    fn age(&self) -> Option<String> {
        let timed = self.since.as_deref().is_some_and(|s| s.contains('T'));
        match (
            self.may_be_running() && timed,
            self.age_hours,
            self.age_days,
        ) {
            (true, Some(h), _) => Some(format!("{h}h")),
            (_, _, Some(d)) => Some(format!("{d}d")),
            _ => None,
        }
    }
}

/// When the task last went to `doing` — the claim rides on that
/// transition, so its date is the claim's.
fn claim_date(t: &Task) -> Option<String> {
    t.log.iter().rev().find_map(|l| {
        let e = crate::parse::parse_log_line(l);
        (e.to == Some(Status::Doing)).then_some(e.date).flatten()
    })
}

/// Every claimed `doing` task that `me` does not hold, oldest claim first;
/// a claim with no dated transition sorts last. `me` is the session
/// author: with none there is no "this session", and every claim is
/// someone else's. `now` is the clock's stamp, a minute stamp or a date.
pub(super) fn started_elsewhere<'a>(
    tasks: &[&'a Task],
    me: Option<&str>,
    now: &str,
) -> Vec<Started<'a>> {
    let now_secs = crate::views::stamp_secs(now);
    let mut rows: Vec<Started> = tasks
        .iter()
        .filter(|t| t.status == Status::Doing)
        .filter_map(|t| {
            let claimed_by = t.claimed_by.as_deref().map(str::trim)?;
            if claimed_by.is_empty() || me == Some(claimed_by) {
                return None;
            }
            let since = claim_date(t);
            let age_days = since
                .as_deref()
                .and_then(|d| crate::clock::days_between(d, now))
                .map(|d| d.max(0));
            let age_hours = since
                .as_deref()
                .and_then(crate::views::stamp_secs)
                .zip(now_secs)
                .map(|(then, now)| (now - then).max(0) / 3_600);
            Some(Started {
                id: &t.id,
                title: &t.title,
                claimed_by,
                since,
                age_days,
                age_hours,
            })
        })
        .collect();
    rows.sort_by(|a, b| {
        (a.since.is_none(), a.since.as_deref(), a.id).cmp(&(
            b.since.is_none(),
            b.since.as_deref(),
            b.id,
        ))
    });
    rows
}

/// Whose `doing` tasks are whose, by the chain `start` claims by, so a
/// claim reads here as it was made: the claims another holds, and the line
/// for the ones held under a standing name. An author that cannot be read
/// has claimed nothing, so it holds nothing — the digest never fails over
/// who is asking.
pub(super) fn claims<'a>(
    root: &std::path::Path,
    tasks: &[&'a Task],
    now: &str,
) -> (Vec<Started<'a>>, Option<String>) {
    let who = super::session::Claimant::resolve(root, None).ok().flatten();
    let standing = who.as_ref().and_then(|w| under_standing_name(tasks, w));
    let me = who.map(|w| w.name);
    (started_elsewhere(tasks, me.as_deref(), now), standing)
}

/// The `doing` tasks claimed under the store's default author, when that is
/// who this session is: the name is shared by every session without one of
/// its own, so the line says the tasks may be this session's and that it
/// cannot know.
fn under_standing_name(tasks: &[&Task], who: &super::session::Claimant) -> Option<String> {
    if !who.standing {
        return None;
    }
    let mut ids: Vec<&str> = tasks
        .iter()
        .filter(|t| t.status == Status::Doing && t.claimed_by.as_deref() == Some(&who.name))
        .map(|t| t.id.as_str())
        .collect();
    if ids.is_empty() {
        return None;
    }
    if ids.len() > ROWS {
        ids.truncate(ROWS);
        ids.push("\u{2026}");
    }
    // Name and ids first, so the clamp can only cost the explanation.
    Some(clamp_bytes(
        &format!(
            "doing under {}, the store's default author: {} \u{2014} yours only if this \
             session started them; no session author is set",
            crate::cli::sanitize(&who.name),
            ids.join(", ")
        ),
        LINE_CLAMP,
    ))
}

/// The block. First the claims a session may still hold, as one line: the
/// weather has their titles and claimants, so the line is the instruction
/// and `shown` ids with their ages. Then the work that was left: the line
/// that says to take it, directly ahead of `next →`, and `shown` rows —
/// id, who and how long ago, title, in that order so the clamp can only
/// cost title — with the rest as a count and the query that lists them.
/// Neither is printed with nothing under it.
pub(super) fn lines(rows: &[Started], shown: usize) -> Vec<String> {
    let (running, left): (Vec<&Started>, Vec<&Started>) =
        rows.iter().partition(|r| r.may_be_running());
    let mut out = Vec::new();
    if !running.is_empty() {
        let mut ids: Vec<String> = running
            .iter()
            .take(shown)
            .map(|r| {
                r.age()
                    .map_or_else(|| r.id.to_string(), |a| format!("{} ({a})", r.id))
            })
            .collect();
        if running.len() > shown {
            ids.push(format!("+{} more", running.len() - shown));
        }
        out.push(clamp_bytes(
            &format!(
                "claimed <{PARALLEL_HOURS}h ago, may be running \u{2014} leave unless handed to \
                 you: {}",
                ids.join(", ")
            ),
            LINE_CLAMP,
        ));
    }
    if left.is_empty() {
        return out;
    }
    out.push(format!(
        "started in other sessions {PARALLEL_HOURS}h+ ago, still doing ({}) \u{2014} finish or \
         release these first (reopen <id> releases):",
        left.len()
    ));
    for r in left.iter().take(shown) {
        let age = r.age().map_or(String::new(), |a| format!(", {a}"));
        out.push(clamp_bytes(
            &format!("- {} [{}{age}] {}", r.id, r.claimed_by, r.title),
            LINE_CLAMP,
        ));
    }
    if left.len() > shown {
        out.push(format!(
            "\u{2026} and {} more \u{2014} q \"{LIST_SQL}\"",
            left.len() - shown
        ));
    }
    out
}

/// Every row, uncapped — the JSON reader does its own cutting.
pub(super) fn json(rows: &[Started]) -> serde_json::Value {
    rows.iter()
        .map(|r| {
            serde_json::json!({ "id": r.id, "title": r.title, "claimed_by": r.claimed_by,
                "since": r.since, "age_days": r.age_days, "age_hours": r.age_hours,
                "may_be_running": r.may_be_running() })
        })
        .collect()
}
