//! A question only the director can answer, held as state: `block --director`
//! records it and `reopen --answer` releases the task with the reply in
//! the director's words. `transition.rs` owns the status change; this file
//! owns what the question adds to it — the reason a held task carries,
//! its log notes, the refusals, and the comment an answer becomes.

use crate::parse::{ParsedTask, Status};

/// The `blocked-reason` of a task held with `--director` alone: a blocked
/// task always has a reason, and this one says what kind of block it is.
pub(crate) const REASON: &str = "a question for the director";
/// The note on the transition `reopen --answer` makes. Lint reads it as
/// the record that the question was put and answered.
pub(crate) use crate::lint_prose::DIRECTOR_ANSWERED as ANSWERED;

/// The log note of a block that holds a question: the prose reason first
/// when one was given, then the question.
pub(super) fn block_note(reason: Option<&str>, question: &str) -> String {
    match reason {
        Some(reason) => format!("{reason} \u{2014} {REASON}: {question}"),
        None => format!("{REASON}: {question}"),
    }
}

/// Where a held question will surface, and the one call that releases it.
pub(super) fn release(id: &str) -> String {
    format!("prime leads with it until it is answered: reopen {id} --answer \"<their words>\"")
}

/// Under the transition line of a block that holds a question.
pub(super) fn print_release(id: &str) {
    println!("{}", release(id));
}

/// Under the path of a batch task filed holding a question: the state it
/// was filed in, and the same release.
pub(super) fn filed_line(id: &str) -> String {
    format!("  blocked \u{2014} {REASON}; {}", release(id))
}

/// The question and the reason a task document carries, as `block` takes
/// them: one line each, no control characters. `None` when the document
/// holds no question.
pub(super) fn filed(task: &crate::parse::Task) -> Result<Option<(&str, Option<&str>)>, String> {
    let Some(question) = task.director_question.as_deref().map(str::trim) else {
        return Ok(None);
    };
    let reason = task
        .blocked_reason
        .as_deref()
        .map(str::trim)
        .filter(|r| !r.is_empty());
    for (key, value) in [
        ("director-question", Some(question)),
        ("blocked-reason", reason),
    ] {
        let Some(value) = value else { continue };
        if value.contains('\n') {
            return Err(format!(
                "`{key}:` runs over a line \u{2014} on a task that holds a question for the \
                 director it is one line, as `block` takes it"
            ));
        }
        crate::cli::reject_controls(key, value, false)?;
    }
    Ok(Some((question, reason)))
}

/// The question a task takes to the archive when it is closed or dropped
/// while it holds one.
pub(super) fn unanswered(task: &crate::parse::Task) -> Option<&str> {
    task.director_question
        .as_deref()
        .filter(|_| task.status == Status::Blocked)
}

/// The log entry of a question that left with its task, ahead of the
/// transition that took it.
pub(super) fn unanswered_entry(stamp: &str, question: &str) -> String {
    format!("{stamp} question for the director went unanswered \u{2014} {question}")
}

/// Under the transition line of a close or a drop that took a question
/// with it.
pub(super) fn print_unanswered(question: &str) {
    println!(
        "{}",
        crate::cli::sanitize(&format!(
            "the question held for the director went unanswered: {question}"
        ))
    );
}

/// The question `id` holds, when it is blocked on one.
pub(super) fn held(root: &std::path::Path, id: &str) -> Option<String> {
    let tasks_dir = root.join("docs").join("meshwork");
    match crate::archive::locate(&tasks_dir, id)?.parse() {
        ParsedTask::Valid(task) if task.status == Status::Blocked => task.director_question,
        _ => None,
    }
}

/// A reply and who recorded it, as `reopen` carries them.
pub(super) struct Answer {
    pub(super) text: String,
    pub(super) author: String,
}

/// What `reopen` does about the question `id` holds, decided before
/// anything is written: no question and no answer is a plain reopen; a
/// question with no answer, or an answer with no question, is refused; a
/// question with an answer yields the reply and the session that heard it.
pub(super) fn answer_for(
    root: &std::path::Path,
    id: &str,
    answer: Option<&str>,
) -> Result<Option<Answer>, String> {
    match (held(root, id), answer) {
        (None, None) => Ok(None),
        (Some(_), None) => Err(format!(
            "cannot reopen {id}: it holds a question for the director \u{2014} put it to them, \
             then: reopen {id} --answer \"<their words>\""
        )),
        (None, Some(_)) => Err(format!(
            "cannot reopen {id} --answer: it holds no question for the director \u{2014} \
             `reopen {id}` alone"
        )),
        (Some(_), Some(raw)) => {
            let text = crate::cli::prose_payload(raw)?.replace('\r', "");
            let text = text.trim().to_string();
            if text.is_empty() {
                return Err(format!(
                    "cannot reopen {id}: --answer is empty \u{2014} it takes the director's words"
                ));
            }
            // The template is not an answer, as it is not a waive reason.
            if text
                .find('<')
                .is_some_and(|open| text[open..].contains('>'))
            {
                return Err(format!(
                    "cannot reopen {id}: --answer carries a placeholder (`<\u{2026}>`) \u{2014} \
                     it takes the director's words as they said them"
                ));
            }
            crate::cli::reject_controls("answer", &text, true)?;
            let author = super::notes::resolve_author(root, None)?.ok_or(
                "no author to record the answer under: set MESHWORK_AUTHOR, or add \
                 default_author to docs/meshwork/config.toml",
            )?;
            Ok(Some(Answer { text, author }))
        }
    }
}

/// The comment an answer becomes: the question as it was held, then the
/// reply, both quoted — the quote is what makes the words the director's.
pub(super) fn answer_comment(stamp: &str, question: &str, answer: &Answer) -> String {
    format!(
        "{stamp} [{}] director, asked \"{question}\": \"{}\"",
        answer.author,
        answer.text.replace('\n', "\n  ")
    )
}
