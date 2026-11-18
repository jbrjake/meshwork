//! The skill's shape. The plugin ships `.claude/skills/meshwork/` whole, and
//! SKILL.md loads into every session that invokes the skill, so it is the
//! rules, the daily loop and a map; what a verb takes beyond that is in a
//! file under `references/`, read when its row of the map applies.

use std::path::{Path, PathBuf};

fn skill_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(".claude/skills/meshwork")
}

/// What most sessions run, measured: the percentage of sessions that used
/// each verb at least once (`scripts/survey/verbs.py` over 619 sessions on
/// the 0.5 line, 2026-11-18). The next verb down, `tree`, is at 33.
/// This is data. Re-measure and edit it; the root follows.
const MOST_SESSIONS: &[(&str, u32)] = &[
    ("show", 98),
    ("start", 88),
    ("close", 87),
    ("comment", 86),
    ("set", 84),
    ("add", 83),
    ("lint", 77),
    ("q", 76),
    ("search", 66),
    ("asks", 60),
];
/// The flags more than half of those sessions used: `add`'s five between
/// 51 and 55, and `set --handoff` at 74.
const MOST_FLAGS: &[&str] = &[
    "--docs",
    "--verify",
    "--cat",
    "--body",
    "--seq",
    "--handoff",
];

/// A reference most sessions have to open is the root with a file read in
/// front of it. Every verb and flag most sessions use is taught in the
/// root's own prose: named outside the map, whose rows only point.
#[test]
fn skill_root_teaches_what_most_sessions_run() {
    let skill = std::fs::read_to_string(skill_dir().join("SKILL.md")).unwrap();
    let prose: String = skill
        .lines()
        .filter(|l| !l.starts_with('|'))
        .collect::<Vec<_>>()
        .join("\n");
    let taught = |needle: &str| {
        prose.match_indices(needle).any(|(i, _)| {
            let after = prose[i + needle.len()..].chars().next();
            !after.is_some_and(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        })
    };
    let mut missing: Vec<String> = MOST_SESSIONS
        .iter()
        .filter(|(verb, _)| !taught(&format!("`{verb}")))
        .map(|(verb, share)| format!("`{verb}` — {share}% of sessions run it"))
        .collect();
    missing.extend(
        MOST_FLAGS
            .iter()
            .filter(|flag| !taught(flag))
            .map(|flag| format!("`{flag}` — more than half of sessions use it")),
    );
    assert!(
        missing.is_empty(),
        "SKILL.md names these only on a map row, or not at all — most sessions use them, so \
         the root teaches them:\n{}",
        missing.join("\n")
    );
}

/// Every `references/<name>.md` a text names.
fn reference_links(text: &str) -> Vec<String> {
    text.split("references/")
        .skip(1)
        .filter_map(|rest| {
            let name: String = rest
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
                .collect();
            let name = name.trim_end_matches('.').to_string();
            let markdown = Path::new(&name)
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("md"));
            markdown.then_some(name)
        })
        .collect()
}

/// A reference nothing routes to is a file nobody opens, and one that does
/// not say when to read it gives its reader no reason to. Every file under
/// `references/` sits on a row of SKILL.md's map table and opens with when
/// to read it, and every reference a page of the skill names exists.
#[test]
fn skill_map_routes_every_reference() {
    let dir = skill_dir();
    let skill = std::fs::read_to_string(dir.join("SKILL.md")).unwrap();
    let rows: Vec<&str> = skill.lines().filter(|l| l.starts_with('|')).collect();
    let mut names: Vec<String> = std::fs::read_dir(dir.join("references"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert!(!names.is_empty(), "the skill ships no references");

    let mut faults = Vec::new();
    let mut pages = vec![("SKILL.md".to_string(), skill.clone())];
    for name in &names {
        let link = format!("`references/{name}`");
        if !rows.iter().any(|row| row.contains(&link)) {
            faults.push(format!("{name}: on no row of SKILL.md's map"));
        }
        let text = std::fs::read_to_string(dir.join("references").join(name)).unwrap();
        let opener = text
            .lines()
            .find(|l| !l.starts_with('#') && !l.trim().is_empty())
            .unwrap_or_default();
        if !opener.starts_with("Read this ") {
            faults.push(format!(
                "{name}: its first paragraph does not open with when to read it (`Read this …`)"
            ));
        }
        pages.push((format!("references/{name}"), text));
    }
    for (page, text) in &pages {
        for link in reference_links(text) {
            if !names.contains(&link) {
                faults.push(format!(
                    "{page}: names references/{link}, which does not exist"
                ));
            }
        }
    }
    assert!(
        faults.is_empty(),
        "the skill does not disclose progressively:\n{}",
        faults.join("\n")
    );
}
