//! The skill's shape. The plugin ships `.claude/skills/meshwork/` whole, and
//! SKILL.md loads into every session that invokes the skill, so it is the
//! rules, the daily loop and a map; what a verb takes beyond that is in a
//! file under `references/`, read when its row of the map applies.

use std::path::{Path, PathBuf};

fn skill_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(".claude/skills/meshwork")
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
