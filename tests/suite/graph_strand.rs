// Part of `graph::` (included by graph.rs, so the test path stays flat):
// the strand read's model held equal to the statements DESIGN publishes.
// The statements are read out of the document, never copied here, so the
// text a session runs and the rows the binary computes cannot part.

use crate::strand_union;
use meshwork::strand::{read, Seeds, Strand};

/// The tables of a strand, in the order the read prints them.
const STRAND_TABLES: [&str; 4] = ["size", "umbrellas", "ready blockers", "asks"];

/// The fenced SQL of DESIGN's strand section, in order: the clause every
/// statement leads with, then one statement a table.
fn strand_published() -> Vec<String> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/DESIGN-meshwork.md");
    let design = std::fs::read_to_string(path).unwrap();
    let from = design
        .find("**The strand read**")
        .expect("DESIGN has the strand section");
    let section = &design[from..];
    let to = section
        .find("\nRegistry durability:")
        .expect("the strand section ends where the registry paragraph starts");
    let blocks: Vec<String> = section[..to]
        .split("```sql\n")
        .skip(1)
        .map(|block| block[..block.find("```").unwrap()].to_string())
        .collect();
    assert_eq!(
        blocks.len(),
        1 + STRAND_TABLES.len(),
        "the section publishes the clause and one statement a table"
    );
    blocks
}

/// The published clause with these seeds in its two lists. A list with no
/// seed holds the empty string, which no gid and no label is.
fn strand_clause(clause: &str, seeds: &Seeds) -> String {
    let list = |items: &[String]| {
        if items.is_empty() {
            return "''".to_string();
        }
        let quoted: Vec<String> = items
            .iter()
            .map(|item| format!("'{}'", item.replace('\'', "''")))
            .collect();
        quoted.join(", ")
    };
    let mut sql = clause.to_string();
    for (hole, items) in [
        ("'<repo#id>', …", &seeds.roots),
        ("'<label>', …", &seeds.labels),
    ] {
        assert_eq!(sql.matches(hole).count(), 1, "the clause has one {hole}");
        sql = sql.replace(hole, &list(items));
    }
    sql
}

/// The model's tables rendered the way SQL rows come back: every value a
/// string, NULL as the empty string.
fn strand_rust_tables(s: &Strand) -> Vec<Vec<Vec<String>>> {
    let n = |v: i64| v.to_string();
    let stores = |waits: &[(String, i64)]| {
        let each: Vec<String> = waits.iter().map(|(repo, k)| format!("{repo} {k}")).collect();
        each.join(", ")
    };
    vec![
        s.size
            .iter()
            .map(|r| vec![r.repo.clone(), r.status.clone(), n(r.n)])
            .collect(),
        s.umbrellas
            .iter()
            .map(|u| {
                vec![
                    u.gid.clone(),
                    u.status.clone(),
                    n(u.done),
                    n(u.children),
                    u.closed.clone().unwrap_or_default(),
                    stores(&u.waits_on),
                    u.title.clone().unwrap_or_default(),
                ]
            })
            .collect(),
        s.blockers
            .iter()
            .map(|b| {
                vec![
                    b.gid.clone(),
                    n(b.waiting),
                    n(b.place),
                    n(b.queued),
                    b.claimed_by.clone().unwrap_or_default(),
                    b.title.clone(),
                ]
            })
            .collect(),
        s.asks
            .iter()
            .map(|a| vec![a.state.to_string(), n(a.n)])
            .collect(),
    ]
}

/// A union with the views the published statements read, registered once
/// for every read of it.
struct StrandUnion {
    stores: Vec<RepoStore>,
    ctx: datafusion::prelude::SessionContext,
    published: Vec<String>,
}

impl StrandUnion {
    async fn of(stores: Vec<RepoStore>) -> Self {
        let published = strand_published();
        let ctx = session_for(&stores, &[]).unwrap();
        // No statement reads the clock; any conforming one registers the views.
        let clock = Clock {
            now_secs: 1_786_000_000,
            source: "override",
            window_days: 7,
        };
        register(&ctx, &clock, Some(&published.concat()))
            .await
            .unwrap();
        Self {
            stores,
            ctx,
            published,
        }
    }

    /// The scope and the four tables as the published SQL gives them: the
    /// clause alone, then the clause with each statement.
    async fn sql_tables(&self, seeds: &Seeds) -> Vec<Vec<Vec<String>>> {
        let clause = strand_clause(&self.published[0], seeds);
        let mut out = Vec::new();
        let scope = "SELECT g FROM strand ORDER BY g".to_string();
        for statement in std::iter::once(&scope).chain(&self.published[1..]) {
            out.push(sql_rows(&self.ctx, &format!("{clause}{statement}")).await);
        }
        out
    }
}

/// One union under one set of seeds: the model's scope and its four
/// tables against the published SQL's, row for row and in its order.
async fn strand_same(label: &str, union: &StrandUnion, roots: &[&str], labels: &[&str]) -> Strand {
    let own = |items: &[&str]| items.iter().map(ToString::to_string).collect();
    let seeds = Seeds {
        roots: own(roots),
        labels: own(labels),
    };
    let strand = read(&union.stores, &seeds);
    let sql = union.sql_tables(&seeds).await;
    let scope: Vec<Vec<String>> = strand.scope.iter().map(|g| vec![g.clone()]).collect();
    assert_eq!(scope, sql[0], "{label}: the scope");
    for (i, rust) in strand_rust_tables(&strand).iter().enumerate() {
        assert_eq!(rust, &sql[i + 1], "{label}: {}", STRAND_TABLES[i]);
    }
    strand
}

/// A table as lines, columns joined by ` | `, for stating one by hand.
fn strand_lines(table: &[Vec<String>]) -> Vec<String> {
    table.iter().map(|row| row.join(" | ")).collect()
}

/// The two shared fixtures. Between them every table has rows: the linked
/// pair has an umbrella, a need across the seam, a lane and every answer
/// state; `fixtures/portfolio`'s stores have labels and a nested tree.
async fn strand_on_the_fixtures() {
    let root = fixtures_root();
    let load = |rel: &str| load_repo(&root.join(rel)).unwrap();

    let linked = StrandUnion::of(vec![
        load("conformance/linked/left"),
        load("conformance/linked/right"),
    ])
    .await;
    let roots = [
        "left#lf-umb0001",
        "left#lf-need001",
        "left#lf-ask0001",
        "left#lf-ask0002",
        "left#lf-ask0003",
        "right#rt-lane001",
    ];
    let s = strand_same("linked", &linked, &roots, &[]).await;
    assert_eq!(s.umbrellas.len(), 1, "linked: the umbrella");
    assert_eq!(s.asks.len(), 3, "linked: every answer state");
    let waiting = |gid: &str| s.blockers.iter().find(|b| b.gid == gid).map(|b| b.waiting);
    assert_eq!(waiting("right#rt-dep0001"), Some(1), "a need across the seam");
    assert_eq!(waiting("right#rt-lane003"), Some(2), "the lane's root");
    assert_eq!(waiting("right#rt-lane002"), None, "which its middle waits on");

    let portfolio = StrandUnion::of(vec![load("alpha"), load("beta")]).await;
    let s = strand_same("portfolio, a root", &portfolio, &["alpha#az-s4g0"], &[]).await;
    assert_eq!(s.scope.len(), 6, "the tree under the root");
    let s = strand_same("portfolio, a label", &portfolio, &[], &["perf"]).await;
    assert!(s.umbrellas.is_empty(), "no labelled task has a child");
    assert_eq!(s.blockers.len(), 1, "one ready task the labelled wait on");
    let s = strand_same(
        "portfolio, both",
        &portfolio,
        &["alpha#az-s4g0", "beta#bz-s3q1"],
        &["perf", "reliability"],
    )
    .await;
    assert_eq!(s.umbrellas.len(), 4, "portfolio: the nested umbrellas");
    assert!(s.size.iter().any(|r| r.repo == "beta"), "and both stores");
    let s = strand_same("portfolio, neither", &portfolio, &["alpha#az-none"], &["none"]).await;
    assert!(s.scope.is_empty(), "seeds that name nothing reach nothing");
}

/// The union written for the rule's edges, stated by hand: what the scope
/// leaves out, and each table whole.
async fn strand_on_its_edges() {
    let dir = tempfile::tempdir().unwrap();
    strand_union::write(dir.path());
    let stores: Vec<RepoStore> = strand_union::STORES
        .iter()
        .map(|(name, _)| load_repo(&dir.path().join(name)).unwrap())
        .collect();
    let union = StrandUnion::of(stores).await;
    let s = strand_same("edges", &union, &[strand_union::ROOT], &[strand_union::LABEL]).await;

    assert_eq!(s.scope.len(), 20);
    for (gid, why) in [
        ("east#ea-old0001", "a closed task a member needed"),
        ("east#ea-out0001", "a task that waits on a member"),
        ("west#we-umb0001", "the parent of what a need reached"),
        ("west#we-sib0001", "its sibling"),
    ] {
        assert!(!s.scope.contains(gid), "{gid} is outside the scope: {why}");
    }
    assert!(s.scope.contains("west#we-dep0003"), "a live need is followed from any member");

    let t = strand_rust_tables(&s);
    assert_eq!(
        strand_lines(&t[0]),
        [
            "east | blocked | 1",
            "east | done | 4",
            "east | dropped | 1",
            "east | open | 9",
            "north | doing | 1",
            "north | open | 1",
            "west | open | 3",
        ]
    );
    // Live before closed, and a reopened umbrella has no close day. A store
    // counts a task needed there once, however many of the family need it,
    // and a closed child waits on nothing: by edges the root would wait on
    // west 4.
    assert_eq!(
        strand_lines(&t[1]),
        [
            "east#ea-lab0001 | open | 0 | 1 |  | west 2, north 1 | The task ea-lab0001",
            "east#ea-root001 | open | 3 | 10 |  | north 2, west 2 | The task ea-root001",
            "east#ea-sub0001 | done | 1 | 2 | 2026-11-04 |  | The task ea-sub0001",
        ]
    );
    // An ask is nobody's to pick up, so `east#ea-ask0001`, which three
    // members wait on, is not here; nor is `west#we-dep0003`, whose one
    // dependent is closed. `west#we-sib0001` waits on the first blocker
    // from outside the scope and is not counted.
    assert_eq!(
        strand_lines(&t[2]),
        [
            "west#we-dep0001 | 4 | 3 | 5 |  | The task we-dep0001",
            "north#nr-dep0001 | 3 | 2 | 2 |  | The task nr-dep0001",
            "west#we-dep0002 | 3 | 1 | 5 | claude (session_west) | The task we-dep0002",
        ]
    );
    // The closed ask is not counted, and a dropped answer is no answer. One
    // done answer answers, whichever of an ask's answers sorts first.
    assert_eq!(
        strand_lines(&t[3]),
        ["answered | 1", "being answered | 2", "unanswered | 1"]
    );
}

/// The strand read's model against the SQL DESIGN publishes for it: the
/// scope and the four tables, on the linked fixture, on the stores
/// `fixtures/portfolio` names, and on a union written for the rule's edges.
#[tokio::test]
async fn strand_rust_matches_its_sql() {
    strand_on_the_fixtures().await;
    strand_on_its_edges().await;
}
