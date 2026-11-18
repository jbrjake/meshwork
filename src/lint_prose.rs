//! Lint over the prose (mw-xb9prd6): the shapes a session's own text
//! takes when it is laundering authority. Lexical heuristics, warnings,
//! and each finding says it is one — the reader judges the intent.

use crate::lint::{finding, Finding, Severity};
use crate::parse::{Status, Task};

/// Phrases that invoke the owner's authority (matched case-insensitively).
const RULING_PHRASES: &[&str] = &["owner ruled", "owner ruling", "owner call"];

/// A quoted span: the owner's own words, the evidence a ruling rests on.
fn has_quote(text: &str) -> bool {
    let straight = text.matches('"').count() >= 2;
    let curly = text.contains('\u{201c}') && text.contains('\u{201d}');
    straight || curly
}

/// The note on the transition `reopen --answer` makes: the record that a
/// question was put to the owner and answered.
pub(crate) const OWNER_ANSWERED: &str = "owner answered";

/// Phrases that park a decision on the owner, in the order they are tried
/// (matched over lowercased text, whitespace folded, apostrophes straight).
const GATE_PHRASES: &[&str] = &[
    "owner's call",
    "owner call",
    "owner's word",
    "owner's hold",
    "owner's sign-off",
    "owner sign-off",
    "owner signoff",
    "owner's approval",
    "owner approval",
    "owner-gated",
    "waits on the owner",
    "waiting on the owner",
    "wait on the owner",
    "awaiting the owner",
    "awaiting owner",
    "until the owner",
    "owner decides",
    "owner to decide",
    "ask the owner",
    "question for the owner",
    "pending for the owner",
    "left to the owner",
    "pending owner",
    "on owner ruling",
];

/// Lowercased, wrapped lines joined, curly apostrophes straightened: a
/// handoff wraps wherever its author's editor did.
fn folded(text: &str) -> String {
    text.replace('\u{2019}', "'")
        .to_ascii_lowercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// The sign-off a verify waits for: a pattern naming the owner and an act
/// of theirs (`owner ruled`, `owner confirmed`), or a line they sign
/// (`owner:`).
fn sign_off(verify: &str) -> Option<String> {
    let re = regex::Regex::new(r"(?i)\bowner(:|\s+[a-z]+ed\b)").ok()?;
    re.find(verify).map(|m| m.as_str().to_ascii_lowercase())
}

/// `owner-gate-in-prose`: a live task whose block reason, handoff or
/// verify waits on the owner, and which holds no question for them and
/// has no answered one behind it — a hold nobody is asked about.
fn owner_gate(t: &Task, out: &mut Vec<Finding>) {
    let recorded =
        t.owner_question.is_some() || t.log.iter().any(|l| l.trim_end().ends_with(OWNER_ANSWERED));
    if recorded {
        return;
    }
    let said = |field: &str, text: Option<&str>| {
        let text = folded(text?);
        let phrase = GATE_PHRASES.iter().find(|p| text.contains(*p))?;
        Some(format!("{field} says `{phrase}`"))
    };
    let waits = || {
        Some(format!(
            "verify waits on `{}`",
            sign_off(t.verify.as_deref()?)?
        ))
    };
    let Some(found) = said("blocked-reason", t.blocked_reason.as_deref())
        .or_else(|| said("handoff", t.handoff.as_deref()))
        .or_else(waits)
    else {
        return;
    };
    out.push(finding(
        Severity::Warning,
        "owner-gate-in-prose",
        &t.id,
        format!(
            "{found} and the task holds no question for the owner — a hold written into \
             prose is one nobody is asked about: put it to them, or `block {} --owner \
             \"<question>\"` so prime does (a heuristic: a hold the owner placed is theirs \
             to lift)",
            t.id
        ),
    ));
}

/// `ruling-without-quote`: a live task whose body, handoff or comments
/// invoke an owner ruling and quote nothing — a paraphrase wearing the
/// owner's authority. `owner-gate-in-prose` rides the same pass.
pub(crate) fn check(valid: &[&Task], out: &mut Vec<Finding>) {
    for t in valid {
        if matches!(t.status, Status::Done | Status::Dropped) {
            continue;
        }
        owner_gate(t, out);
        let mut text = t.description.clone();
        text.push('\n');
        text.push_str(t.handoff.as_deref().unwrap_or_default());
        for c in &t.comments {
            text.push('\n');
            text.push_str(&c.text);
        }
        let lower = text.to_ascii_lowercase();
        let Some(phrase) = RULING_PHRASES.iter().find(|p| lower.contains(*p)) else {
            continue;
        };
        if has_quote(&text) {
            continue;
        }
        out.push(finding(
            Severity::Warning,
            "ruling-without-quote",
            &t.id,
            format!(
                "says `{phrase}` and quotes nothing — quote the owner's words, or it reads as \
                 the agent's paraphrase (a heuristic: the quote is the evidence)"
            ),
        ));
    }
}
