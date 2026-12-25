//! Lint over the prose (mw-xb9prd6): the shapes a session's own text
//! takes when it is laundering authority. Lexical heuristics, warnings,
//! and each finding says it is one — the reader judges the intent. One
//! finding here reads fields and no prose: `question-unheld`, the question
//! for the director that no block holds.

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
    "director decision needed",
    "director has not ruled",
    "director hasn't ruled",
    "needs the director before",
    "director question:",
    "needs the director's word",
    "without the director's word",
    "stays the director's word",
];

/// The one phrase a body is not read for. A block reason or a handoff
/// that says it is waiting; a body says it of what was already decided
/// ("not in scope, by the director's word").
const CITED_IN_A_BODY: &str = "director's word";

/// Lowercased, wrapped lines joined, curly quotes straightened: a
/// handoff wraps wherever its author's editor did.
fn folded(text: &str) -> String {
    text.replace('\u{2019}', "'")
        .replace(['\u{201c}', '\u{201d}'], "\"")
        .to_ascii_lowercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// The patterns the pass reads prose with, built once for the store.
struct Reader {
    /// A verify's sign-off: the director and an act of theirs (`director
    /// ruled`, `director (approved|ruled)`), or a line they sign
    /// (`director:`).
    sign_off: regex::Regex,
    /// What a store owes the director before it builds: a read-back that
    /// is owed or pending, a choice left for one, and work to read back
    /// before code. Read over folded text.
    read_back: regex::Regex,
    /// Where one sentence of a paragraph ends: closing punctuation, or
    /// the next list item.
    sentence_end: regex::Regex,
    /// Where a paragraph of a body ends: a blank line.
    paragraph_end: regex::Regex,
    /// What makes a sentence a record of the director having spoken: the
    /// day, or the words `ratified` and `verbatim`.
    record: regex::Regex,
    /// A condition before the phrase: the question is not yet one.
    condition: regex::Regex,
}

impl Reader {
    fn new() -> Option<Self> {
        let who = WORDS.join("|");
        let built = |pattern: &str| regex::Regex::new(pattern).ok();
        Some(Self {
            sign_off: built(&format!(r"(?i)\b(?:{who})(:|\s+(?:\((?:\?:)?)?[a-z]+ed\b)"))?,
            read_back: built(&format!(
                r"read[- ]back (?:is )?(?:owed|due|still pending|pending)\b|\bfor read-back\b|read[- ]back(?: \([^)]*\))?(?: to the (?:{who}))? before (?:any )?(?:code|building)\b"
            ))?,
            sentence_end: built(r#"[.?!][*_)"]*\s+|\n\s*(?:[-*]|\d+\.)\s+"#)?,
            paragraph_end: built(r"\n\s*\n")?,
            record: built(r"\b20\d\d-\d\d-\d\d\b|\bratified\b|\bverbatim\b")?,
            condition: built(r"\bif\b")?,
        })
    }

    /// Every hold `text` words, as (where, the words), in the order they
    /// are tried: the gate phrases in each word for the director, then the
    /// read-back. A phrase counts only where it ends a word — `director's
    /// words` and `until the director's key exists` are other sentences —
    /// and not where a number follows: `director's call 7` names a ruling
    /// made. `text` is folded.
    fn holds(&self, text: &str, body: bool) -> Vec<(usize, String)> {
        let mut found = Vec::new();
        for phrase in GATE_PHRASES {
            if body && *phrase == CITED_IN_A_BODY {
                continue;
            }
            for word in WORDS {
                let spelled = phrase.replace(WORDS[0], word);
                let whole = text.match_indices(spelled.as_str()).find(|(at, _)| {
                    let mut after = text[at + spelled.len()..].chars();
                    let next = after.next();
                    let numbered =
                        next == Some(' ') && after.next().is_some_and(|c| c.is_ascii_digit());
                    !numbered && !next.is_some_and(|c| c.is_ascii_alphanumeric() || c == '\'')
                });
                if let Some((at, _)) = whole {
                    found.push((at, spelled));
                }
            }
        }
        if let Some(m) = self.read_back.find(text) {
            found.push((m.start(), m.as_str().to_string()));
        }
        found
    }

    /// The hold a block reason or a handoff words, if it words one.
    fn said(&self, text: &str) -> Option<String> {
        let holds = self.holds(&folded(text), false);
        holds.into_iter().next().map(|(_, phrase)| phrase)
    }

    /// The hold a body words. A body cites the director more often than
    /// it waits on them, so it is read a sentence at a time, and a
    /// sentence is no hold when it records the day they spoke, when the
    /// phrase sits inside a quotation or a code span (words cited, or a
    /// phrase named), or when a condition comes before it. A quotation
    /// runs across sentences, so what is open is carried through the
    /// paragraph and dropped at its end.
    fn said_in_body(&self, body: &str) -> Option<String> {
        self.paragraph_end
            .split(body)
            .find_map(|paragraph| self.said_in_paragraph(paragraph))
    }

    fn said_in_paragraph(&self, paragraph: &str) -> Option<String> {
        let ends = self.sentence_end.find_iter(paragraph).map(|m| m.end());
        let (mut start, mut quotes, mut ticks) = (0, 0, 0);
        for end in ends.chain([paragraph.len()]) {
            let sentence = folded(&paragraph[start..end]);
            start = end;
            let opened = |mark: char, before: usize, at: usize| {
                (before + sentence[..at].matches(mark).count()) % 2 == 1
            };
            let mut holds = if self.record.is_match(&sentence) {
                Vec::new()
            } else {
                self.holds(&sentence, true)
            };
            holds.sort_by_key(|(at, _)| *at);
            let said = holds.into_iter().find_map(|(at, phrase)| {
                let cited = opened('"', quotes, at) || opened('`', ticks, at);
                let conditional = self.condition.is_match(&sentence[..at]);
                (!cited && !conditional).then_some(phrase)
            });
            if said.is_some() {
                return said;
            }
            quotes += sentence.matches('"').count();
            ticks += sentence.matches('`').count();
        }
        None
    }
}

/// `director-gate-in-prose`: a live task whose block reason, handoff,
/// verify or body waits on the director, and which holds no question for
/// them and has no answered one behind it — a hold nobody is asked about.
fn director_gate(reader: &Reader, t: &Task, out: &mut Vec<Finding>) {
    let recorded = t.director_question.is_some()
        || t.log
            .iter()
            .any(|l| l.trim_end().ends_with(DIRECTOR_ANSWERED));
    if recorded {
        return;
    }
    let said = |field: &str, text: Option<&str>| {
        let phrase = reader.said(text?)?;
        Some(format!("{field} says `{phrase}`"))
    };
    let waits = || {
        let sign_off = reader.sign_off.find(t.verify.as_deref()?)?;
        Some(format!(
            "verify waits on `{}`",
            sign_off.as_str().to_ascii_lowercase()
        ))
    };
    let body = || {
        let phrase = reader.said_in_body(&t.description)?;
        Some(format!("body says `{phrase}`"))
    };
    let Some(found) = said("blocked-reason", t.blocked_reason.as_deref())
        .or_else(|| said("handoff", t.handoff.as_deref()))
        .or_else(waits)
        .or_else(body)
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

/// `question-unheld`: a live task that carries `director-question:` and is
/// not blocked. The key holds a question only on a blocked task, so here
/// the queue offers the work and `prime` asks nothing. No heuristic: the
/// fields say it. `director-gate-in-prose` reads the key as the record
/// that the question is held, so this is the one finding for the state.
fn question_unheld(t: &Task, out: &mut Vec<Finding>) {
    if t.status == Status::Blocked || t.director_question.is_none() {
        return;
    }
    out.push(finding(
        Severity::Warning,
        "question-unheld",
        &t.id,
        format!(
            "`director-question:` on a task that is {} \u{2014} nothing holds the question, so \
             the queue offers the task and prime does not ask: `block {} --director \
             \"<question>\"` holds it, or delete the line if it was answered",
            t.status.as_str(),
            t.id
        ),
    ));
}

/// `ruling-without-quote`: a live task whose body, handoff or comments
/// invoke a director ruling and quote nothing — a paraphrase wearing the
/// director's authority. `director-gate-in-prose` and `question-unheld`
/// ride the same pass.
pub(crate) fn check(valid: &[&Task], out: &mut Vec<Finding>) {
    let reader = Reader::new();
    for t in valid {
        if matches!(t.status, Status::Done | Status::Dropped) {
            continue;
        }
        question_unheld(t, out);
        if let Some(reader) = &reader {
            director_gate(reader, t, out);
        }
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
