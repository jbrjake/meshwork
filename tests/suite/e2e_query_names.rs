// The names a query reaches for. Where the missing name failed silently it
// is a column now: `tasks.parent_gid`, and `id` on `labels`, `comments`,
// `log` and `covers`. Where it was refused — `cat`, `to_repo`, `src`, `dst`
// — it resolves once the projection has said no, without widening
// `SELECT *` or changing a query that already plans.

/// Text of `q <sql>`, header first.
fn q_text(repo: &Path, sql: &str) -> String {
    stdout_of(&meshwork(repo).args(["q", sql]).assert().success())
}

/// A store with one of everything the names read: a category, an ask, a
/// parent, a local and a foreign need, a label and a comment.
fn names_store() -> (tempfile::TempDir, std::path::PathBuf, [String; 3]) {
    let (g, repo) = git_repo("work");
    init_store(&repo);
    let umbrella = add_id(
        &repo,
        &["add", "Umbrella", "--cat", "engine/doors", "--verify", "true"],
    );
    let child = add_id(
        &repo,
        &[
            "add", "Child", "--cat", "engine/doors/hinge", "--parent", &umbrella, "--needs",
            &umbrella, "--needs", "other#ot-1", "--label", "hinge", "--verify", "true",
        ],
    );
    let ask = add_id(
        &repo,
        &["add", "Ask", "--to", "wyndam#wy-7", "--verify", "true"],
    );
    meshwork(&repo)
        .args(["comment", &child, "first note", "--as", "tester"])
        .assert()
        .success();
    (g, repo, [umbrella, child, ask])
}

#[test]
fn q_resolves_reached_for_names() {
    let (_g, repo, [umbrella, child, ask]) = names_store();

    // `cat` is `category`, in every clause.
    let out = q_text(
        &repo,
        "SELECT id, cat FROM tasks WHERE cat LIKE 'engine/%' ORDER BY cat",
    );
    assert_eq!(
        out,
        format!(
            "id | cat\n{umbrella} | engine/doors\n{child} | engine/doors/hinge\n(2 rows)\n"
        )
    );

    // One name for the addressee, in `tasks` and in `asks`: the repo.
    let out = q_text(&repo, "SELECT id FROM tasks WHERE to_repo = 'wyndam'");
    assert_eq!(out, format!("id\n{ask}\n(1 rows)\n"));
    let out = q_text(&repo, "SELECT to_repo, to_ref FROM asks");
    assert_eq!(out, "to_repo | to_ref\nwyndam | wyndam#wy-7\n(1 rows)\n");

    // `src` and `dst` are the ends as ids: bare inside the declaring repo —
    // so they join to `tasks.id` — and `repo#id` outside it.
    let out = q_text(
        &repo,
        "SELECT e.src, e.kind, e.dst, t.title FROM edges e JOIN tasks t ON t.id = e.src \
         ORDER BY e.kind, e.dst",
    );
    assert_eq!(
        out,
        format!(
            "src | kind | dst | title\n\
             {child} | needs | other#ot-1 | Child\n\
             {child} | needs | {umbrella} | Child\n\
             {child} | parent | {umbrella} | Child\n(3 rows)\n"
        )
    );

    // `labels`, `comments`, `log` and `covers` carry the task's bare id.
    let out = q_text(
        &repo,
        "SELECT t.title FROM tasks t JOIN labels l ON l.id = t.id WHERE l.label = 'hinge'",
    );
    assert_eq!(out, "title\nChild\n(1 rows)\n");
    let out = q_text(
        &repo,
        &format!("SELECT id, text FROM comments WHERE id = '{child}'"),
    );
    assert_eq!(out, format!("id | text\n{child} | first note\n(1 rows)\n"));
    let out = q_text(
        &repo,
        &format!("SELECT count(*) AS n FROM log WHERE id = '{ask}'"),
    );
    assert_eq!(out, "n\n1\n(1 rows)\n");
    let out = q_text(&repo, "SELECT id FROM covers");
    assert_eq!(out, "id\n(0 rows)\n");
    // Inside a subquery the inner `id` is the side table's own. Without the
    // column the name is read from the enclosing `tasks.id`, and the query
    // is refused.
    let out = q_text(
        &repo,
        "SELECT title FROM tasks WHERE id IN (SELECT id FROM labels WHERE label = 'hinge')",
    );
    assert_eq!(out, "title\nChild\n(1 rows)\n");

    // `parent_gid` joins where the bare `parent` returns nothing.
    let out = q_text(
        &repo,
        "SELECT c.id, p.id AS parent FROM tasks c JOIN tasks p ON p.gid = c.parent_gid",
    );
    assert_eq!(out, format!("id | parent\n{child} | {umbrella}\n(1 rows)\n"));
    let out = q_text(
        &repo,
        "SELECT count(*) AS n FROM tasks c JOIN tasks p ON p.gid = c.parent",
    );
    assert_eq!(out, "n\n0\n(1 rows)\n");

    // A view and a reached-for name in one statement.
    let out = q_text(
        &repo,
        &format!(
            "SELECT t.cat, f.live FROM tasks t JOIN facts f ON f.gid = t.gid WHERE t.id = '{child}'"
        ),
    );
    assert_eq!(out, "cat | live\nengine/doors/hinge | true\n(1 rows)\n");

    // The help lists the columns, and the answered names apart from them.
    let help = stdout_of(&meshwork(&repo).args(["q", "--help"]).assert().success());
    assert!(
        help.contains("body, handoff, parent, parent_gid, director_question\n"),
        "{help}"
    );
    assert!(help.contains("  labels    gid, label, id\n"), "{help}");
    let also: String = help
        .lines()
        .skip_while(|l| !l.starts_with("Also answered"))
        .take_while(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join("\n");
    for name in ["tasks.cat", "tasks.to_repo", "edges.src", "edges.dst"] {
        assert!(also.contains(name), "q --help does not name {name}:\n{help}");
    }
}

/// The projection is what `SELECT *` returns and what a name resolves
/// against first: a query that planned before the answered names existed
/// plans the same way — its own alias of the same word included — and a
/// name still unknown is refused with them in view.
#[test]
fn q_reached_for_names_leave_the_projection_alone() {
    let (_g, repo, _) = names_store();

    let header = |sql: &str| q_text(&repo, sql).lines().next().unwrap().to_string();
    assert_eq!(
        header("SELECT * FROM edges"),
        "src_gid | dst_gid | kind | resolved"
    );
    let tasks = header("SELECT * FROM tasks");
    assert!(
        tasks.ends_with("| handoff | parent | parent_gid | director_question"),
        "{tasks}"
    );
    assert!(
        !tasks.split(" | ").any(|c| c == "cat" || c == "to_repo"),
        "{tasks}"
    );

    // A query's own `src` is its alias — the repo here, not the bare id
    // `edges.src` reads as. As a column, `src` would have taken the GROUP BY.
    let out = q_text(
        &repo,
        "SELECT split_part(src_gid, '#', 1) AS src, count(*) AS n FROM edges GROUP BY src",
    );
    assert_eq!(out, "src | n\nwork | 3\n(1 rows)\n");

    // An unknown name beside an answered one: the refusal is about the
    // unknown name, and its field list carries the answered ones.
    let err = stderr_of(
        &meshwork(&repo)
            .args(["q", "SELECT nope FROM edges WHERE src = 'x'"])
            .assert()
            .failure(),
    );
    assert!(err.contains("No field named nope"), "{err}");
    assert!(err.contains("edges.src, edges.dst"), "{err}");
    assert!(!err.contains("No field named src"), "{err}");

    // A name no table answers to is refused against the projection alone.
    let err = stderr_of(
        &meshwork(&repo)
            .args(["q", "SELECT nope FROM edges"])
            .assert()
            .failure(),
    );
    assert!(err.contains("No field named nope"), "{err}");
    assert!(!err.contains("edges.src,"), "{err}");
}

/// The union resolves them too: `src` is the bare id of the declaring
/// task, `dst` stays `repo#id` when it names another repo's task.
#[test]
fn portfolio_q_resolves_reached_for_names() {
    let (dir, portfolio) = portfolio_fixture();
    let out = stdout_of(
        &meshwork(dir.path())
            .env("MESHWORK_PORTFOLIO", &portfolio)
            .args([
                "portfolio",
                "q",
                "SELECT e.src, e.dst FROM edges e WHERE e.dst = 'beta#bz-c0r3'",
            ])
            .assert()
            .success(),
    );
    assert_eq!(out, "src | dst\naz-x9b2 | beta#bz-c0r3\n(1 rows)\n");
}

/// The line `q` adds to a refusal when the name asked for lives somewhere
/// else — the second line of stderr, under the engine's own message.
fn pointing_line(repo: &Path, sql: &str) -> String {
    let err = stderr_of(&meshwork(repo).args(["q", sql]).assert().failure());
    let mut lines = err.lines().skip_while(|l| !l.starts_with("meshwork: "));
    lines.next();
    lines.next().unwrap_or_default().to_string()
}

/// A refused name that exists as an edge, a view column or a table gets one
/// line saying where; a refused name that exists nowhere gets none.
#[test]
fn q_refusal_names_the_relation_that_has_it() {
    let (_g, repo, _) = names_store();

    for (sql, wants) in [
        // An edge kind, and the view that already joins it.
        (
            "SELECT id FROM tasks WHERE answers IS NOT NULL",
            &["kind = 'answers'", "asks", "answer_gid"][..],
        ),
        ("SELECT id, needs FROM tasks", &["kind = 'needs'", "graph.needs_open"]),
        // Lifecycle times live in `facts`.
        ("SELECT id, closed FROM tasks", &["facts.done_at"]),
        ("SELECT id, closed_at FROM tasks", &["facts.done_at"]),
        ("SELECT id, updated FROM tasks", &["facts.last_activity"]),
        // A table, and a thing no table carries.
        (
            "SELECT id FROM tasks WHERE labels LIKE '%ask%'",
            &["labels is a table", "l.gid = t.gid"],
        ),
        ("SELECT id, docs FROM tasks", &["not projected", "show <id>"]),
        // The names the side tables do not use.
        (
            "SELECT text FROM comments WHERE task_id = 'x'",
            &["id", "gid"],
        ),
        ("SELECT body FROM comments", &["comments.text"]),
        ("SELECT at FROM log", &["date"]),
        ("SELECT \"to\" FROM tasks", &["to_repo", "addressed_to"]),
        // A function by its other name.
        (
            "SELECT group_concat(title) FROM tasks",
            &["string_agg("],
        ),
    ] {
        let line = pointing_line(&repo, sql);
        assert!(line.starts_with("  "), "`{sql}` got no pointing line: {line:?}");
        for want in wants {
            assert!(line.contains(want), "`{sql}`: {line:?} lacks {want:?}");
        }
        assert!(!line.contains("queryable tables"), "`{sql}`: {line:?}");
    }

    // Nothing to point at: the refusal goes straight to the table list —
    // after the engine's own guess, when it makes one.
    let line = pointing_line(&repo, "SELECT nope FROM tasks");
    assert!(line.starts_with("  queryable tables:"), "{line:?}");
    let err = stderr_of(
        &meshwork(&repo)
            .args(["q", "SELECT array_concatt(title) FROM tasks"])
            .assert()
            .failure(),
    );
    assert!(
        err.contains("Did you mean 'array_concat'?\n  queryable tables:"),
        "{err}"
    );

    // `portfolio q` points the same way.
    let (dir, portfolio) = portfolio_fixture();
    let err = stderr_of(
        &meshwork(dir.path())
            .env("MESHWORK_PORTFOLIO", &portfolio)
            .args(["portfolio", "q", "SELECT id, closed FROM tasks"])
            .assert()
            .failure(),
    );
    assert!(err.contains("facts.done_at"), "{err}");
}

/// A subquery that names a column its own relation lacks reads the name from
/// the query around it, and the engine cannot run what that makes. The
/// refusal says which name, which relation it is no column of and where it
/// was read from, then the columns that relation has, in place of the
/// engine's dump of the expression.
#[test]
fn q_refused_subquery_says_what_it_read_from_the_outer_query() {
    let (_g, repo, _) = names_store();
    let refusal = |sql: &str| stderr_of(&meshwork(&repo).args(["q", sql]).assert().failure());

    for sql in [
        "SELECT id FROM tasks WHERE id IN (SELECT id FROM edges WHERE kind = 'needs')",
        "SELECT id FROM tasks WHERE id NOT IN (SELECT id FROM edges WHERE kind = 'needs')",
        // An alias on the relation changes nothing it is called.
        "SELECT id FROM tasks WHERE id IN (SELECT id FROM edges e WHERE e.kind = 'needs')",
    ] {
        let err = refusal(sql);
        assert!(
            err.contains(
                "id is not a column of edges, so the subquery read tasks.id from the query \
                 around it, which the engine cannot run\n  \
                 edges has src_gid, dst_gid, kind, resolved: name one of them, or qualify the \
                 column meant\n  queryable tables:"
            ),
            "`{sql}`: {err}"
        );
        assert!(!err.contains("InSubquery"), "`{sql}`: {err}");
        assert!(!err.contains("Column {"), "`{sql}`: {err}");
    }

    // Whatever the name and the relation, a view included.
    let err = refusal("SELECT id FROM tasks WHERE status IN (SELECT status FROM labels)");
    assert!(
        err.contains("status is not a column of labels, so the subquery read tasks.status"),
        "{err}"
    );
    assert!(err.contains("\n  labels has gid, label, id: "), "{err}");
    let err = refusal("SELECT id FROM tasks WHERE title IN (SELECT title FROM graph)");
    assert!(err.contains("title is not a column of graph, so"), "{err}");

    // A name answered on refusal elsewhere in the subquery does not hide it:
    // the refusal is about `id`, never about `src`.
    let err = refusal("SELECT id FROM tasks WHERE id IN (SELECT id FROM edges WHERE src = 'x')");
    assert!(err.contains("id is not a column of edges, so"), "{err}");
    assert!(!err.contains("No field named src"), "{err}");

    // The side tables carry `id`, and a subquery tied to the outer query on
    // purpose is one the engine runs: both answer as they did.
    let out = q_text(
        &repo,
        "SELECT title FROM tasks WHERE id IN (SELECT id FROM comments)",
    );
    assert_eq!(out, "title\nChild\n(1 rows)\n");
    let out = q_text(
        &repo,
        "SELECT t.title FROM tasks t WHERE EXISTS (SELECT 1 FROM labels l WHERE l.gid = t.gid)",
    );
    assert_eq!(out, "title\nChild\n(1 rows)\n");

    // `portfolio q` says the same.
    let (dir, portfolio) = portfolio_fixture();
    let err = stderr_of(
        &meshwork(dir.path())
            .env("MESHWORK_PORTFOLIO", &portfolio)
            .args([
                "portfolio",
                "q",
                "SELECT id FROM tasks WHERE id IN (SELECT id FROM edges)",
            ])
            .assert()
            .failure(),
    );
    assert!(err.contains("id is not a column of edges, so"), "{err}");
}

/// Every file under `dir` with its bytes, `.git` aside — what a read verb
/// must leave exactly as it found it.
fn tree_bytes(dir: &Path) -> std::collections::BTreeMap<std::path::PathBuf, Vec<u8>> {
    let mut found = std::collections::BTreeMap::new();
    let mut pending = vec![dir.to_path_buf()];
    while let Some(at) = pending.pop() {
        for entry in std::fs::read_dir(&at).unwrap().map(Result::unwrap) {
            let path = entry.path();
            if path.is_dir() {
                if entry.file_name() != ".git" {
                    pending.push(path);
                }
            } else {
                let bytes = std::fs::read(&path).unwrap();
                found.insert(path, bytes);
            }
        }
    }
    found
}

/// `q` and `portfolio q` are reads: SQL that writes a file, defines or
/// drops a table, inserts, or sets a session variable is refused before
/// it runs, and nothing on disk changes. A `SELECT` still answers.
#[test]
fn q_refuses_statements_that_write() {
    let writes = [
        "COPY (SELECT 'overwritten' AS x) TO 'notes.txt' STORED AS CSV",
        "COPY (SELECT 1 AS x) TO 'fresh.csv'",
        "CREATE TABLE scratch AS SELECT 1 AS x",
        "CREATE EXTERNAL TABLE ext (x INT) STORED AS CSV LOCATION 'ext.csv'",
        "CREATE VIEW mine AS SELECT id FROM tasks",
        "INSERT INTO tasks SELECT * FROM tasks",
        "DROP TABLE tasks",
        "SET datafusion.execution.batch_size = 1",
    ];

    let (_g, repo) = git_repo("work");
    init_store(&repo);
    add_task(&repo, "Kept");
    std::fs::write(repo.join("notes.txt"), "kept\n").unwrap();
    let before = tree_bytes(&repo);
    for sql in writes {
        let err = stderr_of(&meshwork(&repo).args(["q", sql]).assert().failure());
        assert!(err.contains("reads only"), "{sql}: {err}");
        assert_eq!(tree_bytes(&repo), before, "{sql} changed the tree");
    }
    assert_eq!(q_text(&repo, "SELECT title FROM tasks"), "title\nKept\n(1 rows)\n");
    meshwork(&repo).args(["q", "EXPLAIN SELECT title FROM tasks"]).assert().success();
    meshwork(&repo).args(["q", "SELECT count(*) FROM pulse"]).assert().success();

    let (dir, portfolio) = portfolio_fixture();
    std::fs::write(dir.path().join("notes.txt"), "kept\n").unwrap();
    let before = tree_bytes(dir.path());
    for sql in writes {
        let err = stderr_of(
            &meshwork(dir.path())
                .env("MESHWORK_PORTFOLIO", &portfolio)
                .args(["portfolio", "q", sql])
                .assert()
                .failure(),
        );
        assert!(err.contains("reads only"), "portfolio {sql}: {err}");
        assert_eq!(tree_bytes(dir.path()), before, "portfolio {sql} changed the tree");
    }
}
