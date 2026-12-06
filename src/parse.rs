//! Task-file parser (PLAN 0.1): strict serde model over YAML frontmatter plus
//! `## log` / `## comments` tail sections (DESIGN §2–3).
//!
//! Contract: unknown keys warn, never fail (MW-A6); hard failures — missing
//! fences, duplicate top-level keys (union-merge damage), YAML errors, schema
//! violations — become [`ParsedTask::Invalid`] carrying the filename-recovered
//! ID and the error text, so the row stays visible everywhere (MW-I2).

use serde::Deserialize;
use std::path::Path;

// The line grammars (status spellings, log entries, comment identity,
// fence tracking) live in `grammar` (mw-0y66mhb); re-exported here
// because they are part of the parsing contract — only the file moved.
pub use crate::grammar::{
    fence_run, fenced_lines, parse_log_line, refuse_open_fence, Comment, Fence, LogEntry, Status,
};

/// A fully parsed, schema-valid task file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    /// `<alias>-<base32 suffix>` (MW-A4; minted at 7 chars since mw-1b09,
    /// length never validated — pre-existing 4-char IDs stay legal).
    pub id: String,
    /// One-line title.
    pub title: String,
    /// Lifecycle state (MW-E1).
    pub status: Status,
    /// One slash-path, arbitrary depth (MW-B4).
    pub category: Option<String>,
    /// Flat cross-cutting labels (MW-B5).
    pub labels: Vec<String>,
    /// Hard deps; `repo#id` crosses repos (MW-B1/B3).
    pub needs: Vec<String>,
    /// Same-repo nesting edge, child→parent (MW-B1).
    pub parent: Option<String>,
    /// Provenance edge (MW-E4).
    pub discovered_from: Option<String>,
    /// Soft links (MW-B1).
    pub relates: Vec<String>,
    /// Addressee of an ask — a repo name or `repo#id`; surfaced in that
    /// repo's prime/ready via the portfolio union until a non-dropped task
    /// `answers:` it. Read-time join, never a transport (mw-hfvtx0s).
    pub to: Option<String>,
    /// The ask gid this task answers — projects as an `answers` edge;
    /// never gates ready (mw-hfvtx0s).
    pub answers: Option<String>,
    /// Close gate command, run via `sh -c` (MW-E2).
    pub verify: Option<String>,
    /// Repo-relative doc links with optional `#§-anchors` (MW-F1).
    pub docs: Vec<String>,
    /// Clause pins (MW-T1): a clause ref and the hash of its text as
    /// read when the pin was written; a hand-written entry may lack the
    /// hash, which lint reports (`covers-malformed`) rather than the
    /// parser refusing the file.
    pub covers: Vec<Cover>,
    /// Repo-relative attachment paths under `docs/meshwork/attachments/` (MW-K2).
    pub attachments: Vec<String>,
    /// Per-repo order weight; portfolio overlay supersedes (MW-G4).
    pub seq: Option<i64>,
    /// Mirror issue number; set once, absent until mirrored (MW-H3).
    pub github: Option<u64>,
    /// Creation date as written.
    pub created: Option<String>,
    /// Required non-empty iff status is `blocked` (MW-E1; lint enforces).
    pub blocked_reason: Option<String>,
    /// A question only the director can answer, held while `blocked` — set by
    /// `block --director`, removed by `reopen --answer` and by any other way
    /// out of `blocked`. State, where a reason is prose.
    pub director_question: Option<String>,
    /// Advisory claimant while doing/blocked — self-professed via the MW-K1
    /// chain, set by `start`, released by close/drop/reopen (mw-tb6gdr9).
    /// Never a lock; post-merge double-claims are lint's business.
    pub claimed_by: Option<String>,
    /// Waive reason recorded by `close --waive` — loud and queryable (MW-E2).
    pub waived: Option<String>,
    /// Outgoing session's color commentary to the incoming one — the only
    /// authored piece of the handoff view, meaningful only while up next
    /// (DESIGN §7b; stale on done tasks, lint `handoff-stale`).
    pub handoff: Option<String>,
    /// Body text before the first tail section.
    pub description: String,
    /// `## log` entries in file order, continuations joined (MW-E3).
    pub log: Vec<String>,
    /// `## comments` entries in file order (MW-K1).
    pub comments: Vec<Comment>,
    /// Non-fatal findings: unknown keys, filename/id mismatch, stray lines.
    pub warnings: Vec<String>,
}

impl Task {
    /// Newest ISO-dated activity: the max log-entry date (dates are
    /// as-written, so non-date first tokens are skipped), falling back
    /// to `created:`. `None` when the file carries no date anywhere.
    /// Feeds the doing-rot signals (mw-06j1wqe).
    #[must_use]
    pub fn last_activity_date(&self) -> Option<String> {
        self.log
            .iter()
            .filter_map(|entry| {
                let tok = entry.split_whitespace().next()?;
                iso_dated(tok).then(|| tok.to_string())
            })
            .max()
            .or_else(|| self.created.clone().filter(|c| iso_dated(c)))
    }
}

/// `YYYY-MM-DD` prefix check — cheap, and strict enough for judging
/// as-written dates without validating them.
fn iso_dated(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() >= 10
        && b[..4].iter().all(u8::is_ascii_digit)
        && b[4] == b'-'
        && b[5..7].iter().all(u8::is_ascii_digit)
        && b[7] == b'-'
        && b[8..10].iter().all(u8::is_ascii_digit)
}

/// A file that failed to parse — kept visible, never dropped (MW-I2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invalid {
    /// ID recovered from the `<id>-<slug>.md` filename.
    pub id: String,
    /// File name the error belongs to.
    pub file_name: String,
    /// Human-readable parse error.
    pub error: String,
}

/// Outcome of parsing one task file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParsedTask {
    /// Schema-valid task (possibly with warnings).
    Valid(Box<Task>),
    /// Parse failure carried as a loud row (MW-I2).
    Invalid(Invalid),
}

/// One `covers:` entry: a clause ref and, when the tool wrote it, the
/// hash of the clause's text at that moment (MW-T1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cover {
    /// The clause ref as written — `path#sp-<slug>` or `repo#path#sp-<slug>`.
    pub reference: String,
    /// The pinned hash; None when the entry was written without one.
    pub sha: Option<String>,
}

/// The on-disk shapes a `covers:` entry may take: the map the tool
/// writes, or a bare ref someone typed. Both parse; lint tells them apart.
#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum CoverRaw {
    Pinned {
        #[serde(rename = "ref")]
        reference: String,
        #[serde(default)]
        sha: Option<String>,
    },
    Bare(String),
}

impl From<CoverRaw> for Cover {
    fn from(raw: CoverRaw) -> Self {
        match raw {
            CoverRaw::Pinned { reference, sha } => Cover { reference, sha },
            CoverRaw::Bare(reference) => Cover {
                reference,
                sha: None,
            },
        }
    }
}

/// Strict frontmatter model (DESIGN §2). `Option<Vec<_>>` tolerates
/// hand-edited empty keys (`labels:` with no value) as None.
#[derive(Debug, Deserialize)]
struct Frontmatter {
    id: String,
    title: String,
    status: Status,
    #[serde(default)]
    category: Option<String>,
    #[serde(default)]
    labels: Option<Vec<String>>,
    #[serde(default)]
    needs: Option<Vec<String>>,
    #[serde(default)]
    parent: Option<String>,
    #[serde(default, rename = "discovered-from")]
    discovered_from: Option<String>,
    #[serde(default)]
    relates: Option<Vec<String>>,
    #[serde(default)]
    to: Option<String>,
    #[serde(default)]
    answers: Option<String>,
    #[serde(default)]
    verify: Option<String>,
    #[serde(default)]
    docs: Option<Vec<String>>,
    #[serde(default)]
    covers: Option<Vec<CoverRaw>>,
    #[serde(default)]
    attachments: Option<Vec<String>>,
    #[serde(default)]
    seq: Option<i64>,
    #[serde(default)]
    github: Option<u64>,
    #[serde(default)]
    created: Option<String>,
    #[serde(default, rename = "blocked-reason")]
    blocked_reason: Option<String>,
    #[serde(default, rename = "director-question")]
    director_question: Option<String>,
    #[serde(default, rename = "claimed-by")]
    claimed_by: Option<String>,
    #[serde(default)]
    waived: Option<String>,
    #[serde(default)]
    handoff: Option<String>,
}

/// Frontmatter keys the schema knows; anything else warns (MW-A6).
/// `add --batch` rejects unknown keys against this same list (mw-16pyc5g).
pub(crate) const KNOWN_KEYS: &[&str] = &[
    "id",
    "title",
    "status",
    "category",
    "labels",
    "needs",
    "parent",
    "discovered-from",
    "relates",
    "to",
    "answers",
    "verify",
    "docs",
    "covers",
    "attachments",
    "seq",
    "github",
    "created",
    "blocked-reason",
    "director-question",
    "claimed-by",
    "waived",
    "handoff",
];

/// Recover the task ID from a `<alias>-<rand>-<slug>.md` filename: the first
/// two dash segments. The slug is cosmetic and never load-bearing (DESIGN §2).
#[must_use]
pub fn id_from_filename(file_name: &str) -> String {
    let stem = file_name.strip_suffix(".md").unwrap_or(file_name);
    let mut dashes = stem.match_indices('-').map(|(i, _)| i);
    let (Some(_), Some(second)) = (dashes.next(), dashes.next()) else {
        return stem.to_string();
    };
    stem[..second].to_string()
}

/// Parse a task file already read into memory. `file_name` is used for
/// ID recovery on failure and the filename/id mismatch warning.
#[must_use]
pub fn parse_task_str(file_name: &str, text: &str) -> ParsedTask {
    parse_document(file_name, &id_from_filename(file_name), true, text)
}

/// Parse one document of an archive bundle: the bundle's name carries no
/// id, so `id` (the document's own `id:` line) stands in for recovery and
/// the filename check is moot.
#[must_use]
pub fn parse_bundled(bundle_name: &str, id: &str, text: &str) -> ParsedTask {
    parse_document(bundle_name, id, false, text)
}

fn parse_document(file_name: &str, id_hint: &str, check_name: bool, text: &str) -> ParsedTask {
    let invalid = |error: String| {
        ParsedTask::Invalid(Invalid {
            id: id_hint.to_string(),
            file_name: file_name.to_string(),
            error,
        })
    };

    let Some((fm_text, body)) = split_frontmatter(text) else {
        return invalid("missing frontmatter fences (--- … ---)".to_string());
    };
    if let Some(key) = duplicate_top_level_key(fm_text) {
        return invalid(format!(
            "duplicate frontmatter key `{key}` — union-merge damage; run lint --fix"
        ));
    }
    let fm: Frontmatter = match serde_yaml_ng::from_str(fm_text) {
        Ok(fm) => fm,
        Err(e) => return invalid(e.to_string()),
    };

    let mut warnings = Vec::new();
    warn_unknown_keys(fm_text, &mut warnings);
    if check_name && !fm.id.is_empty() && !file_name.starts_with(&format!("{}-", fm.id)) {
        warnings.push(format!(
            "filename `{file_name}` does not start with id `{}` — by-ID lookup globs on the filename prefix",
            fm.id
        ));
    }

    let (description, log, comments) = parse_body(body, &mut warnings);
    ParsedTask::Valid(Box::new(Task {
        id: fm.id,
        title: fm.title,
        status: fm.status,
        category: fm.category,
        labels: fm.labels.unwrap_or_default(),
        needs: fm.needs.unwrap_or_default(),
        parent: fm.parent,
        discovered_from: fm.discovered_from,
        relates: fm.relates.unwrap_or_default(),
        to: fm.to,
        answers: fm.answers,
        verify: fm.verify,
        docs: fm.docs.unwrap_or_default(),
        covers: fm
            .covers
            .unwrap_or_default()
            .into_iter()
            .map(Cover::from)
            .collect(),
        attachments: fm.attachments.unwrap_or_default(),
        seq: fm.seq,
        github: fm.github,
        created: fm.created,
        blocked_reason: fm.blocked_reason,
        director_question: fm.director_question.filter(|q| !q.trim().is_empty()),
        claimed_by: fm.claimed_by,
        waived: fm.waived,
        handoff: fm.handoff,
        description,
        log,
        comments,
        warnings,
    }))
}

/// Parse a task file from disk; read failures are carried as invalid rows,
/// not errors — a broken file must stay visible (MW-I2).
#[must_use]
pub fn parse_task_file(path: &Path) -> ParsedTask {
    let file_name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    match std::fs::read_to_string(path) {
        Ok(text) => parse_task_str(&file_name, &text),
        Err(e) => ParsedTask::Invalid(Invalid {
            id: id_from_filename(&file_name),
            file_name,
            error: format!("unreadable: {e}"),
        }),
    }
}

fn split_frontmatter(text: &str) -> Option<(&str, &str)> {
    let rest = text.strip_prefix("---\n")?;
    match rest.find("\n---\n") {
        Some(end) => Some((&rest[..end], &rest[end + 5..])),
        // Tolerate a file that ends right at the closing fence.
        None => rest.strip_suffix("\n---").map(|fm| (fm, "")),
    }
}

/// Textual scan for duplicate top-level keys — union merge's signature
/// damage (MW-I1). Runs before YAML so the diagnosis is precise.
fn duplicate_top_level_key(fm_text: &str) -> Option<String> {
    let mut seen = std::collections::BTreeSet::new();
    top_level_keys(fm_text).find(|key| !seen.insert(key.clone()))
}

fn top_level_keys(fm_text: &str) -> impl Iterator<Item = String> + '_ {
    fm_text.lines().filter_map(|line| {
        let first = line.chars().next()?;
        if !first.is_ascii_alphabetic() {
            return None;
        }
        let key = line.split(':').next()?;
        key.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
            .then(|| key.to_string())
    })
}

fn warn_unknown_keys(fm_text: &str, warnings: &mut Vec<String>) {
    for key in top_level_keys(fm_text) {
        if !KNOWN_KEYS.contains(&key.as_str()) {
            warnings.push(format!("unknown frontmatter key `{key}`"));
        }
    }
}

#[derive(PartialEq, Clone, Copy)]
enum Section {
    Description,
    Log,
    Comments,
    UnknownHeading,
}

/// Split the body into description / log / comments. The description may
/// contain arbitrary markdown — fenced code blocks keep their content,
/// quoted headings included; the first unfenced `## log` or `## comments`
/// line switches to tail mode, where entries are `- ` bullets with
/// two-space continuations (DESIGN §2).
fn parse_body(body: &str, warnings: &mut Vec<String>) -> (String, Vec<String>, Vec<Comment>) {
    let mut description = String::new();
    let mut entries: Vec<(Section, String)> = Vec::new();
    let mut section = Section::Description;
    let mut fence = Fence::default();

    for line in body.lines() {
        let fenced = fence.observe(line);
        match line.trim_end() {
            _ if fenced => {}
            "## log" => {
                section = Section::Log;
                continue;
            }
            "## comments" => {
                section = Section::Comments;
                continue;
            }
            trimmed if trimmed.starts_with("## ") && section != Section::Description => {
                warnings.push(format!(
                    "unexpected heading `{trimmed}` after tail sections; content ignored"
                ));
                section = Section::UnknownHeading;
                continue;
            }
            _ => {}
        }
        match section {
            Section::Description => {
                description.push_str(line);
                description.push('\n');
            }
            Section::UnknownHeading => {}
            sec @ (Section::Log | Section::Comments) => {
                if let Some(rest) = line.strip_prefix("- ") {
                    entries.push((sec, rest.to_string()));
                } else if let Some(cont) = line.strip_prefix("  ") {
                    match entries.last_mut() {
                        Some((last_sec, text)) if *last_sec == sec => {
                            text.push('\n');
                            text.push_str(cont);
                        }
                        _ => warnings.push(format!("continuation line without an entry: `{line}`")),
                    }
                } else if !line.trim().is_empty() {
                    warnings.push(format!("stray line in tail section: `{line}`"));
                }
            }
        }
    }

    let mut log = Vec::new();
    let mut comments = Vec::new();
    for (sec, entry) in entries {
        match sec {
            Section::Log => log.push(entry),
            Section::Comments => match parse_comment(&entry) {
                Some(c) => comments.push(c),
                None => warnings.push(format!(
                    "malformed comment (want `- <date> [<author>] text`): `- {entry}`"
                )),
            },
            _ => unreachable!("entries only collected for log/comments"),
        }
    }
    (description.trim().to_string(), log, comments)
}

fn parse_comment(entry: &str) -> Option<Comment> {
    let (date, rest) = entry.split_once(' ')?;
    let rest = rest.strip_prefix('[')?;
    let (author, text) = rest.split_once(']')?;
    if date.is_empty() || author.is_empty() {
        return None;
    }
    Some(Comment {
        date: date.to_string(),
        author: author.to_string(),
        text: text.trim_start().to_string(),
    })
}
