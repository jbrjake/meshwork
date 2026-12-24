//! A three-store union written for the strand read's edges, the ones the
//! shared fixtures cannot show: a closed umbrella, needs that cross
//! stores, a blocker that another strand also waits on, an ask a member
//! waits on. Seeded with [`ROOT`] and [`LABEL`], its scope and its four
//! tables are small enough to state by hand, and the tests that read it do.
//!
//! With it, what both of those tests need of a text that publishes the
//! read's statements: its SQL blocks, and the clause with seeds written in.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// The root seed: an umbrella in `east`.
pub const ROOT: &str = "east#ea-root001";

/// The label seed: one umbrella in `east` that no parent joins to the root.
pub const LABEL: &str = "launch";

/// `<store> <id> <status>`, then ` | key: value` for each frontmatter line
/// past those. `log:` adds a log line. `created: -` leaves the key out;
/// without one a task is created at [`CREATED`].
const TASKS: &str = "\
east ea-root001 open
east ea-kid0001 open | parent: ea-root001 | needs: [ea-ask0001, ea-old0001, north#nr-dep0002]
east ea-kid0002 done | parent: ea-root001 | needs: [west#we-dep0003]
east ea-kid0003 open | parent: ea-root001 | needs: [west#we-dep0001, west#we-dep0002, north#nr-dep0001]
east ea-kid0004 blocked | parent: ea-root001 | needs: [west#we-dep0001, ea-ask0001]
east ea-sub0001 done | parent: ea-root001 | log: 2026-11-02T10:00Z open→done — verify exit 0 | log: 2026-11-03T08:00Z done→open — reopened | log: 2026-11-04T23:30Z open→done — verify exit 0
east ea-sub0002 done | parent: ea-sub0001
east ea-sub0003 dropped | parent: ea-sub0001
east ea-ask0001 open | parent: ea-root001 | to: west
east ea-ask0002 open | parent: ea-root001 | to: north
east ea-ask0003 open | parent: ea-root001 | to: north
east ea-ask0004 done | parent: ea-root001 | to: north
east ea-ask0005 open | parent: ea-root001 | to: west
east ea-old0001 done
east ea-lab0001 open | labels: [launch] | needs: [ea-kid0003, ea-kid0004] | log: 2026-11-02T10:00Z open→done — verify exit 0 | log: 2026-11-03T08:00Z done→open — reopened
east ea-lab0002 open | parent: ea-lab0001 | needs: [west#we-dep0001, west#we-dep0002, north#nr-dep0001]
east ea-out0001 open | needs: [ea-kid0003]
west we-umb0001 open
west we-dep0001 open | parent: we-umb0001 | seq: 20
west we-dep0002 open | seq: 10 | claimed-by: claude (session_west)
west we-dep0003 open
west we-sib0001 open | parent: we-umb0001 | needs: [we-dep0001]
west we-rdy0001 open | seq: 20 | created: 2026-10-01
west we-rdy0002 open | seq: 20 | created: -
west we-ans0001 doing | answers: east#ea-ask0001
west we-ans0005 blocked | answers: east#ea-ask0005
north nr-dep0001 open | needs: [nr-pre0001]
north nr-dep0002 doing
north nr-pre0001 done
north nr-ans0002 open | answers: east#ea-ask0003
north nr-ans0003 done | answers: east#ea-ask0003
north nr-ans0004 dropped | answers: east#ea-ask0002
";

/// When a task of the union was created, unless its line says otherwise.
const CREATED: &str = "2026-11-01T09:00Z";

/// The stores of the union and their id aliases, in the order a registry
/// would name them.
pub const STORES: [(&str, &str); 3] = [("east", "ea"), ("west", "we"), ("north", "nr")];

/// The fenced SQL of a text, in order.
pub fn sql_blocks(text: &str) -> Vec<String> {
    text.split("```sql\n")
        .skip(1)
        .map(|block| block[..block.find("```").unwrap()].to_string())
        .collect()
}

/// A published clause with these seeds in its two lists. A list with no
/// seed holds the empty string, which no gid and no label is.
pub fn seeded<S: AsRef<str>>(clause: &str, roots: &[S], labels: &[S]) -> String {
    let list = |items: &[S]| {
        if items.is_empty() {
            return "''".to_string();
        }
        let quoted: Vec<String> = items
            .iter()
            .map(|item| format!("'{}'", item.as_ref().replace('\'', "''")))
            .collect();
        quoted.join(", ")
    };
    let mut sql = clause.to_string();
    for (hole, items) in [("'<repo#id>', …", roots), ("'<label>', …", labels)] {
        assert_eq!(sql.matches(hole).count(), 1, "the clause has one {hole}");
        sql = sql.replace(hole, &list(items));
    }
    sql
}

/// A portfolio directory under `root` whose registry names the union's
/// stores where [`write`] puts them, for a read through the binary.
pub fn register(root: &Path) -> PathBuf {
    let portfolio = root.join("portfolio");
    std::fs::create_dir_all(&portfolio).unwrap();
    let mut repos = String::new();
    let mut paths = String::from("[paths]\n");
    for (store, _) in STORES {
        let _ = write!(repos, "[[repo]]\nname = \"{store}\"\n\n");
        let _ = writeln!(paths, "{store} = \"{}\"", root.join(store).display());
    }
    std::fs::write(portfolio.join("repos.toml"), repos).unwrap();
    std::fs::write(portfolio.join("repos.local.toml"), paths).unwrap();
    portfolio
}

/// Write the union under `root`, one store a directory, and nothing else.
pub fn write(root: &Path) {
    for (store, alias) in STORES {
        let dir = root.join(store).join("docs/meshwork");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("config.toml"),
            format!("alias = \"{alias}\"\nformat = 1\ndefault_author = \"spec\"\n"),
        )
        .unwrap();
    }
    for line in TASKS.lines() {
        let mut parts = line.split(" | ");
        let head: Vec<&str> = parts.next().unwrap().split_whitespace().collect();
        let (store, id, status) = (head[0], head[1], head[2]);
        let mut front = vec![
            format!("id: {id}"),
            format!("title: The task {id}"),
            format!("status: {status}"),
        ];
        let mut created = Some(CREATED);
        let mut log = Vec::new();
        for part in parts {
            let (key, value) = part.split_once(": ").unwrap();
            match (key, value) {
                ("created", "-") => created = None,
                ("created", at) => created = Some(at),
                ("log", entry) => log.push(format!("- {entry}\n")),
                _ => front.push(part.to_string()),
            }
        }
        front.extend(created.map(|at| format!("created: {at}")));
        std::fs::write(
            root.join(store)
                .join("docs/meshwork")
                .join(format!("{id}.md")),
            format!(
                "---\n{}\n---\nA task of the strand union.\n\n## log\n{}",
                front.join("\n"),
                log.concat()
            ),
        )
        .unwrap();
    }
}
