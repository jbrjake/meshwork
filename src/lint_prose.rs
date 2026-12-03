//! Lint over the prose (mw-xb9prd6): the shapes a session's own text
//! takes when it is laundering authority. Lexical heuristics, warnings,
//! and each finding says it is one — the reader judges the intent.

use crate::lint::{finding, Finding, Severity};
use crate::parse::{Status, Task};

/// The two words prose uses for the person a session answers to. The
/// binary says the first and sessions write either, so every phrase below
/// is tried in each, and a finding quotes the one the text used.
const WORDS: [&str; 2] = ["director", "owner"];

/// Phrases that invoke the director's authority (matched case-insensitively).
const RULING_PHRASES: &[&str] = &["director ruled", "director ruling", "director call"];

/// The first of `phrases` that `text` holds, in the word it was written
/// with. `text` is already lowercased.
fn spoken(phrases: &[&str], text: &str) -> Option<String> {
    phrases.iter().find_map(|phrase| {
        WORDS
            .iter()
            .map(|word| phrase.replace(WORDS[0], word))
            .find(|spelled| text.contains(spelled.as_str()))
    })
}

/// A quoted span: the director's own words, the evidence a ruling rests on.
fn has_quote(text: &str) -> bool {
    let straight = text.matches('"').count() >= 2;
    let curly = text.contains('\u{201c}') && text.contains('\u{201d}');
    straight || curly
}

/// The note on the transition `reopen --answer` makes: the record that a
/// question was put to the director and answered.
pub(crate) const DIRECTOR_ANSWERED: &str = "director answered";

/// Phrases that park a decision on the director, in the order they are tried
/// (matched over lowercased text, whitespace folded, apostrophes straight).
const GATE_PHRASES: &[&str] = &[
    "director's call",
    "director call",
    "director's word",
    "director's hold",
    "director's sign-off",
    "director sign-off",
    "director signoff",
    "director's approval",
    "director approval",
    "director-gated",
    "waits on the director",
    "waiting on the director",
    "wait on the director",
    "awaiting the director",
    "awaiting director",
    "until the director",
    "director decides",
    "director to decide",
    "ask the director",
    "question for the director",
    "pending for the director",
    "left to the director",
    "pending director",
    "on director ruling",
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

/// The sign-off a verify waits for: a pattern naming the director and an
/// act of theirs (`director ruled`, `director confirmed`), or a line they
/// sign (`director:`).
fn sign_off(verify: &str) -> Option<String> {
    let re = regex::Regex::new(&format!(r"(?i)\b(?:{})(:|\s+[a-z]+ed\b)", WORDS.join("|"))).ok()?;
    re.find(verify).map(|m| m.as_str().to_ascii_lowercase())
}

/// `director-gate-in-prose`: a live task whose block reason, handoff or
/// verify waits on the director, and which holds no question for them and
/// has no answered one behind it — a hold nobody is asked about.
fn director_gate(t: &Task, out: &mut Vec<Finding>) {
    let recorded = t.director_question.is_some()
        || t.log
            .iter()
            .any(|l| l.trim_end().ends_with(DIRECTOR_ANSWERED));
    if recorded {
        return;
    }
    let said = |field: &str, text: Option<&str>| {
        let phrase = spoken(GATE_PHRASES, &folded(text?))?;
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
        "director-gate-in-prose",
        &t.id,
        format!(
            "{found} and the task holds no question for the director — a hold written into \
             prose is one nobody is asked about: put it to them, or `block {} --director \
             \"<question>\"` so prime does (a heuristic: a hold the director placed is theirs \
             to lift)",
            t.id
        ),
    ));
}

/// `ruling-without-quote`: a live task whose body, handoff or comments
/// invoke a director ruling and quote nothing — a paraphrase wearing the
/// director's authority. `director-gate-in-prose` rides the same pass.
pub(crate) fn check(valid: &[&Task], out: &mut Vec<Finding>) {
    for t in valid {
        if matches!(t.status, Status::Done | Status::Dropped) {
            continue;
        }
        director_gate(t, out);
        let mut text = t.description.clone();
        text.push('\n');
        text.push_str(t.handoff.as_deref().unwrap_or_default());
        for c in &t.comments {
            text.push('\n');
            text.push_str(&c.text);
        }
        let Some(phrase) = spoken(RULING_PHRASES, &text.to_ascii_lowercase()) else {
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
                "says `{phrase}` and quotes nothing — quote the director's words, or it reads as \
                 the agent's paraphrase (a heuristic: the quote is the evidence)"
            ),
        ));
    }
}
