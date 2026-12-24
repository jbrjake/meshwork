// The strand read through the binary (MW-M8): `portfolio strand` over the
// union `strand_union` writes, whose scope and four tables are stated by
// hand in `graph::strand_rust_matches_its_sql`. Here the verb prints them,
// and the statements the skill publishes give the same rows under
// `portfolio q`, which is how an adopter's session runs them.

/// `portfolio strand <args>` over the registry at `portfolio`.
fn strand_read(dir: &Path, portfolio: &Path, args: &[&str]) -> assert_cmd::assert::Assert {
    meshwork(dir)
        .env("MESHWORK_PORTFOLIO", portfolio)
        .args(["portfolio", "strand"])
        .args(args)
        .assert()
}

/// The `data` of a verb's JSON.
fn strand_data(assert: &assert_cmd::assert::Assert) -> serde_json::Value {
    let v: serde_json::Value = serde_json::from_str(&stdout_of(assert)).unwrap();
    v["data"].clone()
}

/// MW-M8: one read says what the seeds were and what the scope came to,
/// then prints the four tables. `--json` carries them whole, and the read
/// leaves `sequence.md` as it found it (MW-S14).
#[test]
fn portfolio_strand() {
    use crate::strand_union::{LABEL, ROOT};
    let dir = tempfile::tempdir().unwrap();
    crate::strand_union::write(dir.path());
    let portfolio = crate::strand_union::register(dir.path());
    // The first entry is done: a verb that consumes the overlay prunes it.
    let sequence = "# sequence\n\n- east#ea-kid0002\n- west#we-dep0001\n";
    std::fs::write(portfolio.join("sequence.md"), sequence).unwrap();

    let out = strand_read(dir.path(), &portfolio, &[ROOT, "--label", LABEL]).success();
    let text = stdout_of(&out);
    assert_eq!(
        text,
        "\
strand east#ea-root001 · label launch — 20 tasks in 3 stores, 15 live
by store (open doing blocked · done dropped):
  east   9 0 1 · 4 1
  north  1 1 0 · 0 0
  west   3 0 0 · 0 0
umbrellas (3; children done of all):
  east#ea-lab0001  0/1 · waits on west 2, north 1  The task ea-lab0001
  east#ea-root001  3/10 · waits on north 2, west 2  The task ea-root001
  east#ea-sub0001  1/2 · closed 2026-11-04  The task ea-sub0001
ready blockers (3; waiting · place in its store's queue · claim):
  west#we-dep0001  4 · 3/5 · unclaimed  The task we-dep0001
  north#nr-dep0001  3 · 2/2 · unclaimed  The task nr-dep0001
  west#we-dep0002  3 · 1/5 · claude (session_west)  The task we-dep0002
asks (4 live): answered 1 · being answered 2 · unanswered 1
"
    );
    assert_eq!(stderr_of(&out), "", "no store skipped, nothing pruned");
    // The read the skill shows a session is this one, line for line.
    let reference = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(".claude/skills/meshwork/references/strand.md");
    let reference = std::fs::read_to_string(reference).unwrap();
    let shown = format!("$ meshwork portfolio strand {ROOT} --label {LABEL}\n{text}```\n");
    assert!(reference.contains(&shown), "the skill's sample is this read's output");

    let json = strand_read(dir.path(), &portfolio, &[ROOT, "--label", LABEL, "--json"]).success();
    let v: serde_json::Value = serde_json::from_str(&stdout_of(&json)).unwrap();
    assert_eq!(v["verb"], "portfolio strand");
    let d = &v["data"];
    assert_eq!(d["seeds"], serde_json::json!({ "roots": [ROOT], "labels": [LABEL] }));
    assert_eq!((&d["tasks"], &d["stores"], &d["live"]), (&20.into(), &3.into(), &15.into()));
    let members = d["members"].as_array().unwrap();
    assert_eq!(members.len(), 20, "every member, by gid");
    assert!(members.contains(&"west#we-dep0003".into()), "{members:?}");
    assert_eq!(d["size"][0], serde_json::json!({ "repo": "east", "status": "blocked", "n": 1 }));
    assert_eq!(
        d["umbrellas"],
        serde_json::json!([
            { "gid": "east#ea-lab0001", "status": "open", "done": 0, "children": 1,
              "closed": null, "title": "The task ea-lab0001",
              "waits_on": [{ "repo": "west", "n": 2 }, { "repo": "north", "n": 1 }] },
            { "gid": "east#ea-root001", "status": "open", "done": 3, "children": 10,
              "closed": null, "title": "The task ea-root001",
              "waits_on": [{ "repo": "north", "n": 2 }, { "repo": "west", "n": 2 }] },
            { "gid": "east#ea-sub0001", "status": "done", "done": 1, "children": 2,
              "closed": "2026-11-04", "title": "The task ea-sub0001", "waits_on": [] },
        ])
    );
    assert_eq!(
        d["blockers"][2],
        serde_json::json!({ "gid": "west#we-dep0002", "waiting": 3, "place": 1, "queued": 5,
            "claimed_by": "claude (session_west)", "title": "The task we-dep0002" })
    );
    assert_eq!(d["blockers"][0]["claimed_by"], serde_json::Value::Null);
    assert_eq!(
        d["asks"],
        serde_json::json!([
            { "state": "answered", "n": 1 },
            { "state": "being answered", "n": 2 },
            { "state": "unanswered", "n": 1 },
        ])
    );
    assert_eq!(d["skipped"], serde_json::json!([]));

    let after = std::fs::read_to_string(portfolio.join("sequence.md")).unwrap();
    assert_eq!(after, sequence, "a read never prunes sequence.md (MW-S14)");
}

/// The verb's JSON tables as `portfolio q` returns rows: a list a row, in
/// the column order of the table's statement.
fn strand_json_rows(d: &serde_json::Value) -> Vec<serde_json::Value> {
    let rows = |table: &str, row: &dyn Fn(&serde_json::Value) -> serde_json::Value| {
        let rows: Vec<serde_json::Value> = d[table].as_array().unwrap().iter().map(row).collect();
        serde_json::Value::Array(rows)
    };
    // The statement gives the stores as one string, and NULL for none.
    let stores = |u: &serde_json::Value| {
        let each: Vec<String> = u["waits_on"]
            .as_array()
            .unwrap()
            .iter()
            .map(|w| format!("{} {}", w["repo"].as_str().unwrap(), w["n"]))
            .collect();
        if each.is_empty() {
            serde_json::Value::Null
        } else {
            each.join(", ").into()
        }
    };
    vec![
        rows("members", &|g| serde_json::json!([g])),
        rows("size", &|r| serde_json::json!([r["repo"], r["status"], r["n"]])),
        rows("umbrellas", &|u| {
            serde_json::json!([
                u["gid"], u["status"], u["done"], u["children"], u["closed"], stores(u), u["title"]
            ])
        }),
        rows("blockers", &|b| {
            serde_json::json!([
                b["gid"], b["waiting"], b["place"], b["queued"], b["claimed_by"], b["title"]
            ])
        }),
        rows("asks", &|a| serde_json::json!([a["state"], a["n"]])),
    ]
}

/// MW-M8: each table has a published statement a session can run and
/// adapt. The skill's reference is what an adopter has of them, so each is
/// taken from there, given its seeds and run through `portfolio q`, and
/// its rows are the verb's, in its order. Three sets of seeds: one set can
/// agree by the symmetry of what it reaches.
#[test]
fn portfolio_strand_tables_are_the_published_sql() {
    use crate::strand_union::{seeded, sql_blocks, LABEL, ROOT};
    let reference = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(".claude/skills/meshwork/references/strand.md");
    let published = sql_blocks(&std::fs::read_to_string(reference).unwrap());
    assert_eq!(published.len(), 5, "the clause, then one statement a table");
    let scope = "SELECT g FROM strand ORDER BY g".to_string();

    let dir = tempfile::tempdir().unwrap();
    crate::strand_union::write(dir.path());
    let portfolio = crate::strand_union::register(dir.path());
    let seedings: [(&[&str], &[&str]); 3] = [(&[ROOT], &[LABEL]), (&[ROOT], &[]), (&[], &[LABEL])];
    for (roots, labels) in seedings {
        let mut args = roots.to_vec();
        for label in labels {
            args.extend(["--label", *label]);
        }
        args.push("--json");
        let read = strand_data(&strand_read(dir.path(), &portfolio, &args).success());
        let tables = strand_json_rows(&read);

        let clause = seeded(&published[0], roots, labels);
        let statements = std::iter::once(&scope).chain(&published[1..]);
        for (table, statement) in tables.iter().zip(statements) {
            let sql = format!("{clause}{statement}");
            let q = meshwork(dir.path())
                .env("MESHWORK_PORTFOLIO", &portfolio)
                .args(["portfolio", "q", &sql, "--json"])
                .assert()
                .success();
            assert_eq!(
                &strand_data(&q)["rows"],
                table,
                "seeds {roots:?} {labels:?}: the verb's rows are this statement's\n{statement}"
            );
        }
        assert!(!tables[0].as_array().unwrap().is_empty(), "{roots:?} {labels:?} reach tasks");
    }
}

/// A seed that names nothing would leave a narrower strand that reads as
/// the whole one, so the read is refused by the seed's name and prints no
/// table. A root is a `repo#id`, under a repo's former name too, or a bare
/// id whose prefix is a registered store's.
#[test]
fn portfolio_strand_refuses_a_seed_that_names_nothing() {
    use crate::strand_union::{LABEL, ROOT};
    let dir = tempfile::tempdir().unwrap();
    crate::strand_union::write(dir.path());
    let portfolio = crate::strand_union::register(dir.path());
    // `east` was once `orient`, and `south` is registered with no checkout.
    let registry = std::fs::read_to_string(portfolio.join("repos.toml")).unwrap();
    let registry = registry.replace(
        "name = \"east\"\n",
        "name = \"east\"\naliases = [\"orient\"]\n",
    );
    std::fs::write(
        portfolio.join("repos.toml"),
        format!("{registry}[[repo]]\nname = \"south\"\n"),
    )
    .unwrap();

    let refused = |args: &[&str], names: &[&str]| {
        let out = strand_read(dir.path(), &portfolio, args).failure();
        assert_eq!(stdout_of(&out), "", "{args:?}: a refused read prints no table");
        let err = stderr_of(&out);
        for name in names {
            assert!(err.contains(name), "{args:?} names {name}: {err}");
        }
        err
    };
    refused(&["east#ea-root01"], &["east#ea-root01"]);
    let err = refused(&[ROOT, "east#ea-nope001", "--label", "lunch", "--label", LABEL], &[
        "east#ea-nope001",
        "lunch",
    ]);
    assert!(!err.contains(ROOT) && !err.contains(LABEL), "only what names nothing: {err}");
    // A store the union did not load holds no task the read can see.
    refused(&["south#so-root001"], &["south#so-root001", "south is not loaded"]);
    // No seed at all: both spellings of one.
    refused(&[], &["<repo>#<id>", "--label"]);

    let first_line = |args: &[&str]| {
        let out = stdout_of(&strand_read(dir.path(), &portfolio, args).success());
        out.lines().next().unwrap_or_default().to_string()
    };
    let whole = "strand east#ea-root001 — 18 tasks in 3 stores, 13 live";
    assert_eq!(first_line(&[ROOT]), whole);
    assert_eq!(first_line(&["ea-root001"]), whole, "a bare id, by its store's prefix");
    assert_eq!(first_line(&["orient#ea-root001"]), whole, "the repo's former name");
    assert_eq!(first_line(&["ea-root001", ROOT]), whole, "one seed named twice is one seed");
    assert_eq!(
        first_line(&["--label", LABEL]),
        "strand label launch — 8 tasks in 3 stores, 8 live"
    );
}

/// The text is a digest: a title is cut at 56 bytes on a character
/// boundary, and a table past twenty rows says how many it left out.
/// `--json` carries every row and every title whole.
#[test]
fn portfolio_strand_text_is_clamped() {
    let dir = tempfile::tempdir().unwrap();
    let store = dir.path().join("big/docs/meshwork");
    std::fs::create_dir_all(&store).unwrap();
    std::fs::write(
        store.join("config.toml"),
        "alias = \"bg\"\nformat = 1\ndefault_author = \"spec\"\n",
    )
    .unwrap();
    let task = |id: &str, title: &str, more: &str| {
        let text = format!(
            "---\nid: {id}\ntitle: \"{title}\"\nstatus: open\n{more}created: 2026-11-01T09:00Z\n\
             ---\nA task of the clamp union.\n\n## log\n"
        );
        std::fs::write(store.join(format!("{id}.md")), text).unwrap();
    };
    // 66 bytes, and the cut for 56 falls inside the first `é`, which is two.
    let long = "Replace the tokenizer under the streaming parser's résumé reader";
    assert!(long.len() > 56 && !long.is_char_boundary(53));
    task("bg-root000", "The root", "");
    for i in 0..22 {
        task(&format!("bg-umb{i:04}"), "An umbrella", "parent: bg-root000\n");
        let kid = format!("parent: bg-umb{i:04}\nneeds: [bg-dep{i:04}]\n");
        task(&format!("bg-kid{i:04}"), "A child", &kid);
        task(&format!("bg-dep{i:04}"), long, "");
    }
    let portfolio = dir.path().join("portfolio");
    std::fs::create_dir_all(&portfolio).unwrap();
    std::fs::write(portfolio.join("repos.toml"), "[[repo]]\nname = \"big\"\n").unwrap();
    let paths = format!("[paths]\nbig = \"{}\"\n", dir.path().join("big").display());
    std::fs::write(portfolio.join("repos.local.toml"), paths).unwrap();

    let out = stdout_of(&strand_read(dir.path(), &portfolio, &["big#bg-root000"]).success());
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines[0], "strand big#bg-root000 — 67 tasks in 1 store, 67 live");
    let at = |start: &str| lines.iter().position(|l| l.starts_with(start)).unwrap();
    let (umbrellas, blockers, asks) = (at("umbrellas ("), at("ready blockers ("), at("asks"));
    assert!(lines[umbrellas].starts_with("umbrellas (23;"), "{out}");
    assert_eq!(blockers - umbrellas - 1, 21, "twenty umbrellas and the line for the rest:\n{out}");
    assert_eq!(lines[blockers - 1], "  … and 3 more (--json for the rest)");
    assert!(lines[blockers].starts_with("ready blockers (22;"), "{out}");
    assert_eq!(asks - blockers - 1, 21, "twenty blockers and the line for the rest:\n{out}");
    assert_eq!(lines[asks - 1], "  … and 2 more (--json for the rest)");
    assert_eq!(lines[asks], "asks: none live");
    assert_eq!(
        lines[blockers + 1],
        "  big#bg-dep0000  1 · 1/22 · unclaimed  Replace the tokenizer under the streaming parser's r…"
    );
    let title = lines[blockers + 1].rsplit("  ").next().unwrap();
    assert!(title.len() <= 56, "{} bytes: {title}", title.len());

    let json = strand_read(dir.path(), &portfolio, &["big#bg-root000", "--json"]).success();
    let d = strand_data(&json);
    assert_eq!(d["umbrellas"].as_array().map(Vec::len), Some(23));
    assert_eq!(d["blockers"].as_array().map(Vec::len), Some(22));
    assert_eq!(d["blockers"][0]["title"], long);
}
