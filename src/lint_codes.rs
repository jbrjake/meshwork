//! Every code a lint finding carries, in one list.
//!
//! `lint --explain <code>` reads it to tell a code with no finding from a
//! code lint does not have. Both constructors of a finding assert their
//! code is here, so a new code arrives with its line or fails its first
//! test.

/// The codes, sorted.
pub const CODES: &[&str] = &[
    "alias-charset",
    "alias-collision",
    "anchor-missing",
    "archive-loose",
    "attachment-missing",
    "attachment-size",
    "blocked-no-reason",
    "cache-tracked",
    "claim-stale",
    "close-attempts",
    "covers-malformed",
    "cycle-needs",
    "cycle-parent",
    "dangling",
    "dangling-sequence",
    "description-size",
    "director-gate-in-prose",
    "discovered-cycle",
    "doc-missing",
    "doc-repo-unknown",
    "doing-stale",
    "doing-unclaimed",
    "double-claim",
    "duplicate-id",
    "duplicate-key",
    "fence-unclosed",
    "file-size",
    "gitattributes-union",
    "handoff-cites-closed",
    "handoff-stale",
    "implicit-edge",
    "misplaced",
    "needs-behind",
    "no-verify",
    "override-collision",
    "parent-crossrepo",
    "parent-rollup",
    "parse",
    "path-escape",
    "question-unheld",
    "ready-stale",
    "registry-collision",
    "renamed-repo",
    "ruling-without-quote",
    "schema",
    "seq-collision",
    "shim-missing",
    "shim-stale",
    "spec-drift",
    "status-unlogged",
    "stray-tail-content",
    "unknown-key",
    "unknown-path-override",
    "verify-changed-since-approval",
    "verify-malformed",
    "verify-no-runner",
    "verify-path-missing",
    "verify-self-satisfying",
    "verify-shell",
    "verify-trivial",
    "views-unavailable",
];

/// Whether lint has `code`.
#[must_use]
pub fn known(code: &str) -> bool {
    CODES.binary_search(&code).is_ok()
}

/// The codes a mistyped `code` is nearest: those sharing one of its
/// hyphen-separated words, or a prefix of four letters. Empty when it
/// resembles none.
#[must_use]
pub fn near(code: &str) -> Vec<&'static str> {
    let words: Vec<&str> = code.split('-').filter(|w| w.len() >= 4).collect();
    let head = code.get(..4);
    CODES
        .iter()
        .copied()
        .filter(|c| {
            c.split('-').any(|w| words.contains(&w)) || head.is_some_and(|h| c.starts_with(h))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_are_sorted_and_distinct() {
        assert!(CODES.windows(2).all(|w| w[0] < w[1]));
    }

    #[test]
    fn near_finds_a_misspelling_and_nothing_for_noise() {
        let near_shell = near("verify-shel");
        assert!(near_shell.contains(&"verify-shell") && !near_shell.contains(&"fence-unclosed"));
        assert!(near("nosuchcode").is_empty());
    }
}
