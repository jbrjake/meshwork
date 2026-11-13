//! `asks` (mw-jf47g1h, MW-M2): the asks in full, both directions — every
//! live ask addressed to this repo, and every ask this repo owes elsewhere
//! — counted and ordered by what each needs next: unanswered, being
//! answered, answered and not yet closed by its asker. Under an ask out,
//! one line of what its answerer wrote; last, the single ask to take next.
//! The same read-time join `prime` and `ready` render capped; this is the
//! verb their footnotes name, uncapped by definition. The union is read
//! once; nothing is written and nothing is sent.

use crate::addressed::{answered_suffix, Answer, Ask, Outbound};

/// What an ask needs next, by its answer's state.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Group {
    Unanswered,
    BeingAnswered,
    Answered,
}

const GROUPS: [Group; 3] = [Group::Unanswered, Group::BeingAnswered, Group::Answered];

/// One line of the answerer's words under a row: enough to tell asks
/// apart; `show <ask>` prints the text whole.
const SAID_WIDTH: usize = 240;

impl Group {
    fn of(answer: Option<&Answer>) -> Self {
        match answer {
            None => Self::Unanswered,
            Some(a) if a.is_done() => Self::Answered,
            Some(_) => Self::BeingAnswered,
        }
    }

    fn slug(self) -> &'static str {
        match self {
            Self::Unanswered => "unanswered",
            Self::BeingAnswered => "being-answered",
            Self::Answered => "answered",
        }
    }

    /// The heading; the close is the asker's, `here` for an ask out and
    /// `there` for an ask in.
    fn label(self, closes: &str) -> String {
        match self {
            Self::Unanswered => "unanswered".to_string(),
            Self::BeingAnswered => "being answered".to_string(),
            Self::Answered => format!("answered and not yet closed {closes}"),
        }
    }
}

pub(crate) fn run(json: bool) -> Result<(), String> {
    let root = crate::cli::require_store_root()?;
    let store = crate::store::load_repo(&root).map_err(|e| e.to_string())?;
    let union = crate::addressed::union();
    let inbound = union
        .as_deref()
        .map_or_else(Vec::new, |s| crate::addressed::inbound_of(s, &store.repo));
    let asks_out = crate::addressed::outbound(&store, union.as_deref());
    let today = crate::clock::today();

    if json {
        emit(&inbound, &asks_out, &today, union.is_some());
    } else {
        print_text(&inbound, &asks_out, &today, union.is_some());
    }
    Ok(())
}

/// The oldest answered ask out — the one to read, adopt and close before
/// any other. One id, never a list: answered asks are taken one at a time.
fn next_out(asks_out: &[Outbound]) -> Option<&Outbound> {
    asks_out
        .iter()
        .find(|a| Group::of(a.answer.as_ref()) == Group::Answered)
}

/// `1 unanswered · 1 being answered · 2 answered and not yet closed here`
/// — all three states, zeros included, so the line reads the same way
/// every time.
fn counts(closes: &str, groups: &[Group]) -> String {
    GROUPS
        .iter()
        .map(|g| {
            format!(
                "{} {}",
                groups.iter().filter(|x| *x == g).count(),
                g.label(closes)
            )
        })
        .collect::<Vec<_>>()
        .join(" \u{b7} ")
}

/// Rows in the `ready` spellings, so what a session read there matches
/// what it reads here; a direction with nothing says so, and an inbox with
/// no registry says why it is empty. The header and the rows are as they
/// have always printed: the counts are one line of their own under the
/// header, and the states show as the order the rows come in.
fn print_text(inbound: &[Ask], asks_out: &[Outbound], today: &str, registry: bool) {
    println!("asks in ({}):", inbound.len());
    if inbound.is_empty() {
        println!(
            "  (none{})",
            if registry {
                ""
            } else {
                " \u{2014} no registry loaded; inbound asks live in other stores"
            }
        );
    } else {
        let groups: Vec<Group> = inbound
            .iter()
            .map(|a| Group::of(a.answer.as_ref()))
            .collect();
        println!("  {}", counts("there", &groups));
        for group in GROUPS {
            for (a, _) in inbound.iter().zip(&groups).filter(|(_, g)| **g == group) {
                let age = a
                    .age_days(today)
                    .map_or(String::new(), |d| format!("  ({d}d)"));
                println!(
                    "  {}  {}{age}{}",
                    a.gid,
                    crate::cli::sanitize(&a.title),
                    answered_suffix(a.answer.as_ref(), "  ")
                );
            }
        }
    }
    println!("asks out ({}):", asks_out.len());
    if asks_out.is_empty() {
        println!("  (none)");
        return;
    }
    let groups: Vec<Group> = asks_out
        .iter()
        .map(|a| Group::of(a.answer.as_ref()))
        .collect();
    println!("  {}", counts("here", &groups));
    for group in GROUPS {
        for (a, _) in asks_out.iter().zip(&groups).filter(|(_, g)| **g == group) {
            let age = a
                .age_days(today)
                .map_or(String::new(), |d| format!("  ({d}d)"));
            println!(
                "  {}  \u{2192} {}  {}{age}{}",
                a.id,
                crate::cli::sanitize(&a.to),
                crate::cli::sanitize(&a.title),
                answered_suffix(a.answer.as_ref(), "  ")
            );
            // What the answerer wrote sits in their store; the asker reads
            // it here before arguing from its own task bodies.
            if let Some(said) = a.answer.as_ref().and_then(|ans| ans.said.as_ref()) {
                println!(
                    "      | {}",
                    crate::cli::sanitize(&said.one_line(SAID_WIDTH))
                );
            }
        }
    }
    if let Some(next) = next_out(asks_out) {
        println!(
            "  next: {} \u{2014} the oldest answered: read what it was told, adopt that, \
             close it and commit before taking another",
            next.id
        );
    }
}

/// `in` and `out`, each row with its age, its answer — the answerer's
/// words included — and its `group`; `next` is the one ask out to take;
/// `registry` says whether the inbound side could be read at all.
fn emit(inbound: &[Ask], asks_out: &[Outbound], today: &str, registry: bool) {
    let answer = |a: Option<&Answer>| crate::cli::query::answer_json_said(a);
    let mut rows_in = Vec::new();
    let mut rows_out = Vec::new();
    for group in GROUPS {
        for a in inbound
            .iter()
            .filter(|a| Group::of(a.answer.as_ref()) == group)
        {
            rows_in.push(serde_json::json!({ "gid": a.gid, "title": a.title,
                "created": a.created, "age_days": a.age_days(today),
                "answered_by": answer(a.answer.as_ref()), "group": group.slug() }));
        }
        for a in asks_out
            .iter()
            .filter(|a| Group::of(a.answer.as_ref()) == group)
        {
            rows_out.push(
                serde_json::json!({ "id": a.id, "title": a.title, "to": a.to,
                "created": a.created, "age_days": a.age_days(today),
                "answered_by": answer(a.answer.as_ref()), "group": group.slug() }),
            );
        }
    }
    crate::cli::emit_json(
        "asks",
        &serde_json::json!({ "registry": registry, "in": rows_in, "out": rows_out,
            "next": next_out(asks_out).map(|a| a.id.clone()) }),
    );
}
