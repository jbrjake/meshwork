//! The frontmatter-key pass of an `add --batch` document. `handle:` comes
//! out (it never persists); a supplied `id:` and a non-open `status:` are
//! refused, `blocked` being left for the caller to refuse or file once the
//! task is parsed; the flag's name for a slot is rewritten to its schema key;
//! values are normalized to what the flags would write; and every key the
//! schema does not know is collected, so one refusal names them all.

use crate::parse::KNOWN_KEYS;
use std::fmt::Write as _;

pub(super) struct Entry {
    pub(super) handle: Option<String>,
    /// Frontmatter with the `handle:` line stripped, every key in its
    /// schema spelling, refs unresolved.
    pub(super) fm: String,
    pub(super) body: String,
    /// The document said `status: blocked`. The line is not in `fm`: a
    /// task is filed blocked only by the question it holds for the
    /// director, and whether it holds one is read from its parse.
    pub(super) blocked: bool,
    /// Keys neither the schema nor `SPELLINGS` knows, as written.
    unknown: Vec<String>,
}

/// The refusal of a `status:` a batch does not file.
pub(super) fn status_refusal(value: &str) -> String {
    format!(
        "status: {value} — a batch files open tasks; start, block, \
         close and drop are the only ways to any other status"
    )
}

/// Input names read as a schema key: the flag that fills the same slot
/// (`--cat`, `--doc`, `--label`, `--from`) is the name an author carries
/// into the file. Only the schema key is ever written.
const SPELLINGS: &[(&str, &str)] = &[
    ("cat", "category"),
    ("doc", "docs"),
    ("label", "labels"),
    ("from", "discovered-from"),
];

/// Keys whose value is a sequence — a second line for one of them is an
/// author reaching for the repeatable flag, and the refusal shows the form.
const LIST_KEYS: &[&str] = &["labels", "needs", "relates", "docs"];

pub(super) fn parse_entry(fm: &str, body: &str) -> Result<Entry, String> {
    let mut handle = None;
    let mut blocked = false;
    let mut kept = String::new();
    let mut unknown = Vec::new();
    // Schema key → the spelling that first wrote it in this task.
    let mut seen: Vec<(&str, &str)> = Vec::new();
    for line in fm.lines() {
        // Indented lines and `- ` items continue the key above them.
        if !line.chars().next().is_some_and(|c| c.is_ascii_alphabetic()) {
            kept.push_str(line);
            kept.push('\n');
            continue;
        }
        let Some((written, rest)) = line.split_once(':') else {
            return Err(format!("`{}` is not a `key: value` line", line.trim_end()));
        };
        let key = SPELLINGS
            .iter()
            .find(|(spelling, _)| *spelling == written)
            .map_or(written, |(_, schema)| *schema);
        if key == "handle" {
            let name = rest.trim();
            if name.is_empty()
                || !name
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
            {
                return Err(format!(
                    "handle `{name}` must be non-empty [A-Za-z0-9_-] — it is referenced as @{name}"
                ));
            }
            handle = Some(name.to_string());
            continue;
        }
        if key == "id" {
            return Err(
                "ids are minted, never supplied — drop `id:` and use `handle:` for local refs"
                    .to_string(),
            );
        }
        if !KNOWN_KEYS.contains(&key) {
            if !unknown.iter().any(|k| k == written) {
                unknown.push(written.to_string());
            }
            continue;
        }
        // One line per key, whichever name it goes by: past this point a
        // repeat would reach the parser as a duplicate schema key the
        // author never wrote.
        if let Some((_, first)) = seen.iter().find(|(k, _)| *k == key) {
            return Err(repeated_key(key, first, written));
        }
        seen.push((key, written));
        // A batch files open tasks: close is the one door to done, drop to
        // dropped, start and block to the rest — each writes the log line a
        // bare status never gets. `blocked` waits for the parse: beside a
        // question for the director it is the state the batch files.
        if key == "status" {
            match rest.trim().trim_matches(['"', '\'']) {
                "open" => {}
                "blocked" => {
                    blocked = true;
                    continue;
                }
                value => return Err(status_refusal(value)),
            }
        }
        // `add --docs` takes scalar links and writes the sequence form; the
        // batch slot accepts the same shape. A flow sequence or a block
        // (empty rest) passes through.
        if key == "docs" {
            let link = rest.trim();
            if !link.is_empty() && !link.starts_with('[') {
                let _ = writeln!(kept, "docs:\n  - {link}");
                continue;
            }
        }
        let line = format!("{key}:{rest}");
        kept.push_str(normalize_value(key, &line).as_deref().unwrap_or(&line));
        kept.push('\n');
    }
    Ok(Entry {
        handle,
        fm: kept,
        body: body.to_string(),
        blocked,
        unknown,
    })
}

fn repeated_key(key: &str, first: &str, written: &str) -> String {
    if first != written {
        return format!("`{first}:` and `{written}:` are one key — keep one");
    }
    let mut msg = format!("`{written}:` is given twice — one line per key");
    if LIST_KEYS.contains(&key) {
        let _ = write!(msg, "; several values are `{key}: [a, b]`");
    }
    msg
}

/// One refusal for every key the batch does not know: each with its task's
/// position and handle and, when one is a slip away, the schema key meant;
/// the keys a batch takes close it, for the key nothing is near.
pub(super) fn refuse_unknown_keys(entries: &[Entry]) -> Result<(), String> {
    let mut rows = String::new();
    let mut count = 0;
    for (i, entry) in entries.iter().enumerate() {
        let n = i + 1;
        for key in &entry.unknown {
            count += 1;
            let _ = write!(rows, "  batch task {n}");
            if let Some(handle) = &entry.handle {
                let _ = write!(rows, " (@{handle})");
            }
            let _ = write!(rows, ": `{key}`");
            if let Some(near) = nearest_key(key) {
                let _ = write!(rows, " — the schema key is `{near}`");
            }
            rows.push('\n');
        }
    }
    if count == 0 {
        return Ok(());
    }
    let head = if count == 1 {
        "unknown frontmatter key".to_string()
    } else {
        format!("{count} unknown frontmatter keys")
    };
    let takes = batch_keys().collect::<Vec<_>>().join(", ");
    let spellings = SPELLINGS
        .iter()
        .map(|(spelling, schema)| format!("{spelling} for {schema}"))
        .collect::<Vec<_>>()
        .join(", ");
    Err(format!(
        "{head} — schema keys only; the whole batch is refused, nothing written\n\
         {rows}a batch takes: {takes}\n\
         and reads {spellings}"
    ))
}

/// Every key a batch document may carry, in schema order: `handle`, then
/// the schema's keys less the minted `id`.
fn batch_keys() -> impl Iterator<Item = &'static str> {
    std::iter::once("handle").chain(KNOWN_KEYS.iter().copied().filter(|k| *k != "id"))
}

/// The schema key an unknown one is a slip away from: one edit for a short
/// key, two for a key of six letters or more. Past that a suggestion
/// misleads more often than it helps, and the list of keys answers instead.
fn nearest_key(unknown: &str) -> Option<&'static str> {
    batch_keys()
        .map(|key| (edit_distance(unknown, key), key))
        .filter(|(distance, _)| *distance <= 2 && distance * 3 <= unknown.len())
        .min_by_key(|(distance, _)| *distance)
        .map(|(_, key)| key)
}

/// Levenshtein distance over bytes — schema keys are ASCII.
fn edit_distance(a: &str, b: &str) -> usize {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.iter().enumerate() {
        let mut diagonal = row[0];
        row[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let substitute = diagonal + usize::from(ca != cb);
            diagonal = row[j + 1];
            row[j + 1] = substitute.min(row[j] + 1).min(row[j + 1] + 1);
        }
    }
    row[b.len()]
}

/// The plain values the flags take. A scalar string key whose bare value
/// YAML would misread — `: ` inside, a trailing `:`, ` #`, a leading
/// indicator — is re-emitted through `write::yaml_scalar`, exactly as
/// `add "title" --verify …` writes it. A bare scalar in a list slot
/// (`needs: @b`, `labels: ask`, a quoted `needs: "@b"`) becomes a
/// one-element flow sequence, as `docs:` already does; `@handle` refs
/// resolve afterwards. A value already quoted, a block scalar, a
/// collection, or an empty rest passes through untouched; numeric, enum,
/// id and timestamp keys are never touched — an id or a `repo#id` never
/// needs quoting, and the edge keys carry `@handle` refs that resolve
/// after this pass.
fn normalize_value(key: &str, line: &str) -> Option<String> {
    const SCALARS: &[&str] = &[
        "title",
        "category",
        "verify",
        "blocked-reason",
        "director-question",
        "claimed-by",
        "waived",
        "handoff",
    ];
    const LISTS: &[&str] = &["needs", "relates", "labels"];
    let rest = line.get(key.len() + 1..)?.trim();
    if rest.is_empty() || rest.starts_with(['|', '>']) {
        return None;
    }
    if SCALARS.contains(&key) {
        if rest.starts_with(['"', '\'']) {
            return None;
        }
        let quoted = crate::write::yaml_scalar(rest);
        (quoted != rest).then(|| format!("{key}: {quoted}"))
    } else if LISTS.contains(&key) && !rest.starts_with(['[', '{']) {
        Some(format!("{key}: [{rest}]"))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nearest_key_suggests_a_slip_and_nothing_further() {
        for (typed, meant) in [
            ("catgory", "category"),
            ("verfiy", "verify"),
            ("need", "needs"),
            ("discovered_from", "discovered-from"),
            ("sec", "seq"),
        ] {
            assert_eq!(nearest_key(typed), Some(meant), "{typed}");
        }
        for far in ["sevrity", "tag", "tags", "deps", "priority", "do"] {
            assert_eq!(nearest_key(far), None, "{far}");
        }
    }

    #[test]
    fn every_spelling_names_a_schema_key() {
        for (spelling, schema) in SPELLINGS {
            assert!(KNOWN_KEYS.contains(schema), "{spelling} → {schema}");
            assert!(!KNOWN_KEYS.contains(spelling), "{spelling} is a schema key");
        }
    }
}
