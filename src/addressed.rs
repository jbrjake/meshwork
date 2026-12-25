//! Addressed tasks (mw-hfvtx0s): the read-time join. An ask is a task in
//! its author's store carrying `to: <repo>` (or `to: repo#id`); the
//! addressee's prime/ready surface it by scanning the portfolio union at
//! read time. It stops surfacing when a DONE task in the union `answers:`
//! its gid, or when the ask itself goes terminal; while the answering task
//! is merely live the ask stays owed and carries `answered-by <gid>
//! (<status>)` — an intent to answer is not an answer (MW-L2). On the
//! sending side a `to:` task is owed by someone else, not worked here: it
//! leaves its own repo's worklist for an `asks out` line (MW-L5). No
//! broker, no transport, no write into another repo's store — the merge
//! stays the trust unit (mw-egksvhm), and delivery is derived, never pushed.
//!
//! This is the one sanctioned full-union read inside a single-repo verb
//! (director lane 2026-08-17): dep resolution keeps its direct-file-lookup
//! discipline (mw-k7r5), but incoming asks are unknowable in advance — a
//! scan is the mechanism, and the union is ~30ms cold (MW-C4 §portfolio).
//! No registry (or an unreadable one) means no join: quiet empty, exit 0.

use crate::parse::{ParsedTask, Status};
use crate::store::RepoStore;
use std::collections::{BTreeMap, BTreeSet};

/// The task that answers an ask — the one the `asks` view names as
/// `answer_gid`: a done answer over a live one, then the smallest gid. A
/// dropped answer is no answer at all.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answer {
    /// `repo#id` of the answering task.
    pub gid: String,
    /// Its current status — `done` retires the ask; anything else is intent.
    pub status: Status,
    /// What the answering task says for itself, when it says anything.
    pub said: Option<Said>,
}

/// The answerer's own words: the answering task's last comment, or its
/// handoff when it carries no comment. They live in the answerer's store —
/// the asker reads them here instead of going there to look.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Said {
    /// The words are the task's `handoff:` block, not a comment.
    pub handoff: bool,
    /// A comment's date, as written; a handoff block carries none.
    pub date: Option<String>,
    /// A comment's author, as written.
    pub author: Option<String>,
    /// The text, verbatim — foreign content, sanitized where it is rendered.
    pub text: String,
}

impl Said {
    fn of(task: &crate::parse::Task) -> Option<Self> {
        if let Some(c) = task.comments.last() {
            return Some(Self {
                handoff: false,
                date: Some(c.date.clone()),
                author: Some(c.author.clone()),
                text: c.text.clone(),
            });
        }
        let handoff = task.handoff.as_deref().map(str::trim)?;
        (!handoff.is_empty()).then(|| Self {
            handoff: true,
            date: None,
            author: None,
            text: handoff.to_string(),
        })
    }

    /// `<date> [<author>]` for a comment, `handoff` for a handoff.
    #[must_use]
    pub fn heading(&self) -> String {
        match (&self.date, &self.author) {
            (Some(date), Some(author)) if !self.handoff => format!("{date} [{author}]"),
            _ => "handoff".to_string(),
        }
    }

    /// The text cut at the excerpt cap, on a character boundary, and the
    /// bytes left behind.
    #[must_use]
    pub fn capped(&self) -> (&str, usize) {
        let mut end = self.text.len().min(crate::docs::EXCERPT_CAP);
        while !self.text.is_char_boundary(end) {
            end -= 1;
        }
        (&self.text[..end], self.text.len() - end)
    }

    /// One line for a listing: the heading, then the text with its line
    /// breaks folded, cut at `width` characters.
    #[must_use]
    pub fn one_line(&self, width: usize) -> String {
        let folded = self.text.split_whitespace().collect::<Vec<_>>().join(" ");
        let line = format!("{} {folded}", self.heading());
        if line.chars().count() <= width {
            return line;
        }
        let cut: String = line.chars().take(width).collect();
        format!("{cut}\u{2026}")
    }
}

impl Answer {
    /// `answered-by <gid> (<status>)` — the same words on every surface.
    #[must_use]
    pub fn render(&self) -> String {
        format!("answered-by {} ({})", self.gid, self.status.as_str())
    }

    /// True when this answer retires the ask.
    #[must_use]
    pub fn is_done(&self) -> bool {
        self.status == Status::Done
    }
}

/// Every ask gid → its answer, over the loaded stores.
#[must_use]
pub fn answers_of(stores: &[RepoStore]) -> BTreeMap<String, Answer> {
    let mut out: BTreeMap<String, Answer> = BTreeMap::new();
    for store in stores {
        for entry in &store.entries {
            let ParsedTask::Valid(t) = &entry.parsed else {
                continue;
            };
            if t.status == Status::Dropped {
                continue;
            }
            let Some(a) = t.answers.as_deref() else {
                continue;
            };
            let ask = crate::tables::qualify_ref(store, a);
            let cand = Answer {
                gid: store.gid(&t.id),
                status: t.status,
                said: Said::of(t),
            };
            let replace = match out.get(&ask) {
                None => true,
                Some(cur) => {
                    (cand.is_done() && !cur.is_done())
                        || (cand.is_done() == cur.is_done() && cand.gid < cur.gid)
                }
            };
            if replace {
                out.insert(ask, cand);
            }
        }
    }
    out
}

/// Whole days from `created` to `today`; None when absent or unparseable.
/// Clamped at zero — a future stamp is not a negative wait.
fn age_of(created: Option<&str>, today: &str) -> Option<i64> {
    crate::clock::days_between(created?, today).map(|d| d.max(0))
}

/// ` (Dd)` for a row, or nothing when the age is unknown.
fn age_suffix_of(created: Option<&str>, today: &str) -> String {
    age_of(created, today).map_or(String::new(), |d| format!(" ({d}d)"))
}

/// One incoming ask, ready to render.
pub struct Ask {
    /// The ask's home identity — `repo#id` in its author's store.
    pub gid: String,
    /// The ask's title, verbatim.
    pub title: String,
    /// The ask's `created` stamp, as written; its age derives from this
    /// plus the absence of a done answer (mw-r6g9bhe).
    pub created: Option<String>,
    /// The live task answering it, when one exists — rendered, never a
    /// retirement.
    pub answer: Option<Answer>,
}

impl Ask {
    /// Whole days the ask has waited as of `today`.
    #[must_use]
    pub fn age_days(&self, today: &str) -> Option<i64> {
        age_of(self.created.as_deref(), today)
    }
}

/// The longest wait in the inbox — the headline's number.
#[must_use]
pub fn oldest_age_days(asks: &[Ask], today: &str) -> Option<i64> {
    asks.iter().filter_map(|a| a.age_days(today)).max()
}

/// `N ask(s) unanswered, oldest Dd` — the headline tail; None when the
/// inbox is empty.
#[must_use]
pub fn headline_tail(asks: &[Ask], today: &str) -> Option<String> {
    if asks.is_empty() {
        return None;
    }
    let s = if asks.len() == 1 { "" } else { "s" };
    let oldest = oldest_age_days(asks, today).map_or(String::new(), |d| format!(", oldest {d}d"));
    Some(format!("{} ask{s} unanswered{oldest}", asks.len()))
}

/// The verb that lists every ask, in and out, uncapped — what a digest
/// points at when it cannot spend the bytes to list them itself (MW-M2).
pub const LIST_VERB: &str = "meshwork asks";

/// ` (Dd)` for an inbox row, or nothing when the age is unknown.
#[must_use]
pub fn age_suffix(ask: &Ask, today: &str) -> String {
    age_suffix_of(ask.created.as_deref(), today)
}

/// `<sep>answered-by <gid> (<status>)` for a row, or nothing.
#[must_use]
pub fn answered_suffix(answer: Option<&Answer>, sep: &str) -> String {
    answer.map_or(String::new(), |a| format!("{sep}{}", a.render()))
}

/// The portfolio union as the read-time join sees it: every store the
/// registry resolves and this binary can read, or `None` when there is no
/// registry to resolve (quiet by rule — an absent repo, or one whose store
/// does not load, simply contributes nothing, and takes no other repo's
/// asks with it).
#[must_use]
pub fn union() -> Option<Vec<RepoStore>> {
    let registry = crate::registry::quiet_load().ok()??;
    let (stores, _skipped) = crate::registry::load_readable_stores(&registry);
    Some(stores)
}

/// Every name `repo` goes by. With a registry that is its entry's name
/// and aliases, `None` when the registry holds no such repo; with no
/// registry it is the name as given.
#[must_use]
pub fn names_of(registry: Option<&crate::registry::Registry>, repo: &str) -> Option<Vec<String>> {
    let Some(registry) = registry else {
        return Some(vec![repo.to_string()]);
    };
    let (entry, _) = registry.resolve(repo)?;
    let mut names = vec![entry.name.clone()];
    names.extend(entry.aliases.iter().cloned());
    Some(names)
}

/// What the repo `mine` names owes the other stores of the union through
/// their `needs`: the id of each of its tasks a live task of theirs needs,
/// with the repos that wait on it. The edge is in their files, so only the
/// union holds it. The pulse's `owed to others` counts these and `ready
/// --for <repo>` keeps them, so the two are read from here.
#[must_use]
pub fn waited_on(union: &[RepoStore], mine: &[String]) -> BTreeMap<String, BTreeSet<String>> {
    let mut waited: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for store in union.iter().filter(|s| !mine.contains(&s.repo)) {
        for entry in &store.entries {
            let ParsedTask::Valid(waiting) = &entry.parsed else {
                continue;
            };
            if !matches!(
                waiting.status,
                Status::Open | Status::Doing | Status::Blocked
            ) {
                continue;
            }
            for (repo, id) in waiting.needs.iter().filter_map(|n| n.split_once('#')) {
                if mine.iter().any(|name| name == repo) {
                    waited
                        .entry(id.to_string())
                        .or_default()
                        .insert(store.repo.clone());
                }
            }
        }
    }
    waited
}

/// The asks addressed to `me` that no done task answers, oldest first.
/// Best-effort by design: absent repos simply contribute nothing.
#[must_use]
pub fn inbox(me: &str) -> Vec<Ask> {
    union().map_or_else(Vec::new, |stores| inbox_of(&stores, me))
}

/// [`inbox`] over an already-loaded union — one read serves every
/// consumer in a digest.
#[must_use]
pub fn inbox_of(stores: &[RepoStore], me: &str) -> Vec<Ask> {
    let mut asks = inbound_of(stores, me);
    // Retired: a done task answered it. The asker has still to close it,
    // which is theirs to do and no work of the addressee's.
    asks.retain(|a| !a.answer.as_ref().is_some_and(Answer::is_done));
    asks
}

/// Every live ask addressed to `me`, oldest first — the inbox, and with it
/// the asks a done task has answered that their asker has not yet closed.
#[must_use]
pub fn inbound_of(stores: &[RepoStore], me: &str) -> Vec<Ask> {
    let answers = answers_of(stores);
    let mut asks: Vec<(String, Ask)> = Vec::new();
    for store in stores {
        for entry in &store.entries {
            let ParsedTask::Valid(t) = &entry.parsed else {
                continue;
            };
            // Addressee = the repo segment of `to:` (`repo` or `repo#id`).
            let addressee = t.to.as_deref().map(|v| v.split('#').next().unwrap_or(v));
            if addressee != Some(me) {
                continue;
            }
            if matches!(t.status, Status::Done | Status::Dropped) {
                continue; // a terminal ask is not incoming work
            }
            let gid = store.gid(&t.id);
            let answer = answers.get(&gid).cloned();
            asks.push((
                t.created.clone().unwrap_or_default(),
                Ask {
                    gid,
                    title: t.title.clone(),
                    created: t.created.clone(),
                    answer,
                },
            ));
        }
    }
    asks.sort_by(|a, b| (&a.0, &a.1.gid).cmp(&(&b.0, &b.1.gid)));
    asks.into_iter().map(|(_, a)| a).collect()
}

/// One of this store's own asks — owed by its addressee, not worked here.
pub struct Outbound {
    /// The ask's local id.
    pub id: String,
    /// Its title, verbatim.
    pub title: String,
    /// The `to:` value as written (`repo` or `repo#id`).
    pub to: String,
    /// Its `created` stamp, as written.
    pub created: Option<String>,
    /// The task answering it, done or live, when the loaded set holds one.
    pub answer: Option<Answer>,
}

impl Outbound {
    /// Whole days since the ask was filed as of `today`.
    #[must_use]
    pub fn age_days(&self, today: &str) -> Option<i64> {
        age_of(self.created.as_deref(), today)
    }

    /// ` (Dd)` or nothing.
    #[must_use]
    pub fn age_suffix(&self, today: &str) -> String {
        age_suffix_of(self.created.as_deref(), today)
    }
}

/// The store's own non-terminal `to:` tasks, oldest first, each with its
/// answer's state when the union holds one — or the store alone, when
/// there is no registry: the asks are local files and need no join.
#[must_use]
pub fn outbound(store: &RepoStore, union: Option<&[RepoStore]>) -> Vec<Outbound> {
    let answers = match union {
        Some(u) => answers_of(u),
        None => answers_of(std::slice::from_ref(store)),
    };
    let mut out: Vec<Outbound> = store
        .entries
        .iter()
        .filter_map(|e| match &e.parsed {
            ParsedTask::Valid(t) if !matches!(t.status, Status::Done | Status::Dropped) => {
                t.to.as_ref().map(|to| Outbound {
                    id: t.id.clone(),
                    title: t.title.clone(),
                    to: to.clone(),
                    created: t.created.clone(),
                    answer: answers.get(&store.gid(&t.id)).cloned(),
                })
            }
            _ => None,
        })
        .collect();
    out.sort_by(|a, b| {
        (a.created.as_deref().unwrap_or(""), &a.id)
            .cmp(&(b.created.as_deref().unwrap_or(""), &b.id))
    });
    out
}

/// The answer to the ask `gid` as the union sees it — or as the store at
/// `root` sees it when no registry loads. For `show` on an ask.
#[must_use]
pub fn answer_for(root: &std::path::Path, gid: &str) -> Option<Answer> {
    let mut answers = match union() {
        Some(stores) => answers_of(&stores),
        None => answers_of(std::slice::from_ref(&crate::store::load_repo(root).ok()?)),
    };
    answers.remove(gid)
}
