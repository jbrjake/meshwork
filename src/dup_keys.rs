//! The repair of a top-level key that the frontmatter carries twice, as
//! text: what a union merge leaves when both sides wrote the key. A key
//! goes with the lines under it, never the key line alone — a line left
//! behind reads as the tail of whatever key stands above it.

use crate::edit::block_end;

/// One second-or-later occurrence of a key, and what became of it.
pub struct Dropped {
    /// The key line as written.
    pub line: String,
    /// Lines under it that were dropped with it.
    pub under: usize,
    /// Items under it that were moved to the first occurrence's list;
    /// `None` when the block was not a list the first could take.
    pub joined: Option<usize>,
}

impl Dropped {
    /// The log entry's text for this repair, after the stamp.
    #[must_use]
    pub fn log_note(&self) -> String {
        let line = &self.line;
        match (self.joined, self.under) {
            (Some(n), _) => {
                let items = if n == 1 { "item" } else { "items" };
                format!("lint --fix: joined {n} {items} of duplicate `{line}` to the first list (union merge)")
            }
            (None, 0) => {
                format!(
                    "lint --fix: dropped duplicate `{line}` (union merge; kept the first value)"
                )
            }
            (None, n) => {
                let lines = if n == 1 { "line" } else { "lines" };
                format!(
                    "lint --fix: dropped duplicate `{line}` and its {n} {lines} (union merge; kept the first value)"
                )
            }
        }
    }
}

/// The key a top-level frontmatter line opens, if it opens one.
fn key_of(line: &str) -> Option<&str> {
    line.chars()
        .next()
        .filter(char::is_ascii_alphabetic)
        .and_then(|_| line.split(':').next())
}

/// Whether every line under a key is one `  - item` of a plain list.
fn plain_items(under: &[&str]) -> bool {
    under.iter().all(|l| l.starts_with("  - "))
}

/// Remove second-and-later occurrences of top-level keys in the
/// frontmatter, each with the lines under it. When both occurrences are
/// plain block lists the second's items go under the first, one copy of
/// each, so neither side's items are lost; any other second block is
/// dropped whole and the first value stands. Returns the repaired text and
/// what was dropped, or None when no key is duplicated.
#[must_use]
pub fn repair(text: &str) -> Option<(String, Vec<Dropped>)> {
    let rest = text.strip_prefix("---\n")?;
    let end = rest.find("\n---")?;
    let (fm, tail) = (&rest[..end], &rest[end..]);
    let lines: Vec<&str> = fm.lines().collect();

    // Each kept key with its lines; a line that opens no key stands alone.
    let mut kept: Vec<(Option<&str>, Vec<&str>)> = Vec::new();
    let mut dropped = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let Some(key) = key_of(lines[i]) else {
            kept.push((None, vec![lines[i]]));
            i += 1;
            continue;
        };
        let (at, stop) = (i, block_end(&lines, i));
        let under = &lines[at + 1..stop];
        i = stop;
        let Some((_, first)) = kept.iter_mut().find(|(k, _)| *k == Some(key)) else {
            kept.push((Some(key), lines[at..stop].to_vec()));
            continue;
        };
        let bare = format!("{key}:");
        let joins = !under.is_empty()
            && plain_items(under)
            && first[0].trim_end() == bare
            && plain_items(&first[1..]);
        let mut joined = 0;
        if joins {
            for item in under {
                if !first[1..].contains(item) {
                    first.push(item);
                    joined += 1;
                }
            }
        }
        dropped.push(Dropped {
            line: lines[at].to_string(),
            under: if joins { 0 } else { under.len() },
            joined: joins.then_some(joined),
        });
    }
    if dropped.is_empty() {
        return None;
    }
    let body: Vec<&str> = kept.into_iter().flat_map(|(_, l)| l).collect();
    Some((format!("---\n{}{tail}", body.join("\n")), dropped))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_single_line_duplicate_keeps_the_first() {
        let (out, dropped) = repair("---\nid: x\nseq: 5\nseq: 9\n---\n").unwrap();
        assert_eq!(out, "---\nid: x\nseq: 5\n---\n");
        assert_eq!(
            dropped[0].log_note(),
            "lint --fix: dropped duplicate `seq: 9` (union merge; kept the first value)"
        );
        assert!(repair(&out).is_none());
    }

    #[test]
    fn a_second_list_is_not_joined_to_a_flow_list_or_a_list_of_maps() {
        let flow = "---\ndocs: [a.md]\ndocs:\n  - b.md\n---\n";
        let (out, dropped) = repair(flow).unwrap();
        assert_eq!(out, "---\ndocs: [a.md]\n---\n");
        assert_eq!((dropped[0].under, dropped[0].joined), (1, None));

        let maps =
            "---\ncovers:\n  - spec: s#a\n    hash: 1\ncovers:\n  - spec: s#b\n    hash: 2\n---\n";
        let (out, dropped) = repair(maps).unwrap();
        assert_eq!(out, "---\ncovers:\n  - spec: s#a\n    hash: 1\n---\n");
        assert_eq!((dropped[0].under, dropped[0].joined), (2, None));
    }
}
