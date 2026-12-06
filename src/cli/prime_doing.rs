//! The work other sessions started and have not closed, as `prime` names
//! it ahead of `next →`: every `doing` task carrying a claim this session
//! does not hold, in two groups, each under the line that says what to do
//! about it. A claim under a day old may be a session still running beside
//! this one, and is left alone; an older one is work that was left, and is
//! finished or released. The weather describes the same tasks; this block
//! is the instruction, placed where a session is about to take something
//! else. Nothing here reads the store or prints.

use super::prime_render::LINE_CLAMP;
use crate::parse::{Status, Task};
use crate::write::clamp_bytes;

/// Rows shown of each group before the rest becomes a count and the query
/// below.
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

    /// The claim's age as its row shows it: hours while a session may hold
    /// it and its stamp carries a time, days otherwise.
    fn age(&self) -> String {
        let timed = self.since.as_deref().is_some_and(|s| s.contains('T'));
        match (
            self.may_be_running() && timed,
            self.age_hours,
            self.age_days,
        ) {
            (true, Some(h), _) => format!(", {h}h"),
            (_, _, Some(d)) => format!(", {d}d"),
            _ => String::new(),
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

/// One group: its line with the count, `shown` rows — id, who and how long
/// ago, title, in that order so the clamp can only cost title — then the
/// rest as a count and the query that lists them. No rows, no group.
fn group(rows: &[&Started], shown: usize, when: &str, what: &str) -> Vec<String> {
    if rows.is_empty() {
        return Vec::new();
    }
    let mut out = vec![format!(
        "started in other sessions {when}, still doing ({}) \u{2014} {what}:",
        rows.len()
    )];
    for r in rows.iter().take(shown) {
        out.push(clamp_bytes(
            &format!("- {} [{}{}] {}", r.id, r.claimed_by, r.age(), r.title),
            LINE_CLAMP,
        ));
    }
    if rows.len() > shown {
        out.push(format!(
            "\u{2026} and {} more \u{2014} q \"{LIST_SQL}\"",
            rows.len() - shown
        ));
    }
    out
}

/// The block: the claims a session may still hold, under the line that
/// says to leave them, then the work that was left, under the line that
/// says to take it — the instruction to act sits directly ahead of
/// `next →`. Each group shows `shown` rows.
pub(super) fn lines(rows: &[Started], shown: usize) -> Vec<String> {
    let (running, left): (Vec<&Started>, Vec<&Started>) =
        rows.iter().partition(|r| r.may_be_running());
    let mut out = group(
        &running,
        shown,
        &format!("under {PARALLEL_HOURS}h ago"),
        "a session may still be running these: leave them unless the director hands you one",
    );
    out.extend(group(
        &left,
        shown,
        &format!("{PARALLEL_HOURS}h ago or more"),
        "finish or release these first (reopen <id> releases)",
    ));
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
