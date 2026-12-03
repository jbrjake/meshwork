//! The questions held for the director, as `prime` leads with them: every
//! task blocked with `block --director`, oldest first, under one line that
//! says what to do — put them to the director before any other work — and
//! the call that records the reply. The weather names the same tasks as
//! blocked; this block is the instruction, ahead of the inbox and
//! `next →`. Nothing here reads the store or prints.

use super::prime_render::LINE_CLAMP;
use crate::parse::{Status, Task};
use crate::write::clamp_bytes;

/// Rows shown before the rest becomes a count and the verb that lists them.
const ROWS: usize = 5;

/// A task blocked on a question for the director.
pub(super) struct Held<'a> {
    id: &'a str,
    title: &'a str,
    question: &'a str,
    /// The date the task last went to `blocked`, as written.
    since: Option<String>,
    age_days: Option<i64>,
}

/// When the task last went to `blocked`: the question has waited since.
fn blocked_date(t: &Task) -> Option<String> {
    t.log.iter().rev().find_map(|l| {
        let e = crate::parse::parse_log_line(l);
        (e.to == Some(Status::Blocked)).then_some(e.date).flatten()
    })
}

/// Every blocked task that holds a question, the longest wait first; one
/// with no dated block sorts last.
pub(super) fn held<'a>(tasks: &[&'a Task], today: &str) -> Vec<Held<'a>> {
    let mut rows: Vec<Held> = tasks
        .iter()
        .filter(|t| t.status == Status::Blocked)
        .filter_map(|t| {
            let question = t.director_question.as_deref()?;
            let since = blocked_date(t);
            let age_days = since
                .as_deref()
                .and_then(|d| crate::clock::days_between(d, today))
                .map(|d| d.max(0));
            Some(Held {
                id: &t.id,
                title: &t.title,
                question,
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

/// The block: the instruction with the count and the releasing call, then
/// a row each — id, how long it has waited, the question, in that order so
/// the clamp can only cost question — then the rest as a count and the
/// verb that lists them. No rows, no block. The budget never shortens it:
/// everything below gives way first.
pub(super) fn lines(rows: &[Held]) -> Vec<String> {
    if rows.is_empty() {
        return Vec::new();
    }
    let mut out = vec![format!(
        "questions to put to the director before any other work ({}) \u{2014} reopen <id> \
         --answer \"<their words>\" records the reply:",
        rows.len()
    )];
    for r in rows.iter().take(ROWS) {
        let age = r.age_days.map_or(String::new(), |d| format!("[{d}d] "));
        out.push(clamp_bytes(
            &format!("- {} {age}{}", r.id, r.question),
            LINE_CLAMP,
        ));
    }
    if rows.len() > ROWS {
        out.push(format!(
            "\u{2026} and {} more \u{2014} blocked lists them",
            rows.len() - ROWS
        ));
    }
    out
}

/// Every row, uncapped — the JSON reader does its own cutting.
pub(super) fn json(rows: &[Held]) -> serde_json::Value {
    rows.iter()
        .map(|r| {
            serde_json::json!({ "id": r.id, "title": r.title, "question": r.question,
                "since": r.since, "age_days": r.age_days })
        })
        .collect()
}
