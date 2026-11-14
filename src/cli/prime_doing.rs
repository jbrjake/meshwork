//! The work other sessions started and left, as `prime` names it ahead of
//! `next →`: every `doing` task carrying a claim this session does not
//! hold, oldest claim first, under one line that says what to do about
//! them. The weather describes the same tasks; this block is the
//! instruction, placed where a session is about to take something else.
//! Nothing here reads the store or prints.

use super::prime_render::LINE_CLAMP;
use crate::parse::{Status, Task};
use crate::write::clamp_bytes;

/// Rows shown before the rest becomes a count and the query below.
pub(super) const ROWS: usize = 5;
/// What the remainder line names: every `doing` task with its claim.
const LIST_SQL: &str = "SELECT id, claimed_by, title FROM tasks WHERE status = 'doing'";

/// A `doing` task claimed outside this session.
pub(super) struct Started<'a> {
    id: &'a str,
    title: &'a str,
    claimed_by: &'a str,
    /// The date on the claim's log line, as written.
    since: Option<String>,
    age_days: Option<i64>,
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
/// someone else's.
pub(super) fn started_elsewhere<'a>(
    tasks: &[&'a Task],
    me: Option<&str>,
    today: &str,
) -> Vec<Started<'a>> {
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
                .and_then(|d| crate::clock::days_between(d, today))
                .map(|d| d.max(0));
            Some(Started {
                id: &t.id,
                title: &t.title,
                claimed_by,
                since,
                age_days,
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

/// The block: the instruction with the count, `shown` rows — id, who and
/// how long ago, title, in that order so the clamp can only cost title —
/// then the rest as a count and the query that lists them. No rows, no
/// block.
pub(super) fn lines(rows: &[Started], shown: usize) -> Vec<String> {
    if rows.is_empty() {
        return Vec::new();
    }
    let mut out = vec![format!(
        "started in other sessions, still doing ({}) \u{2014} finish or release these first \
         (reopen <id> releases):",
        rows.len()
    )];
    for r in rows.iter().take(shown) {
        let age = r.age_days.map_or(String::new(), |d| format!(", {d}d"));
        out.push(clamp_bytes(
            &format!("- {} [{}{age}] {}", r.id, r.claimed_by, r.title),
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

/// Every row, uncapped — the JSON reader does its own cutting.
pub(super) fn json(rows: &[Started]) -> serde_json::Value {
    rows.iter()
        .map(|r| {
            serde_json::json!({ "id": r.id, "title": r.title, "claimed_by": r.claimed_by,
                "since": r.since, "age_days": r.age_days })
        })
        .collect()
}
