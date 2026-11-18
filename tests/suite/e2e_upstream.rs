// mw-pepfjnw (MW-S18): the `upstream` view — what other registered repos
// closed inside the window that nothing here links to — and the one
// weather line `prime` draws from it: the closures in the repos this
// store's live work waits on, counted since the last look, whose end is a
// stamp in the per-clone `.cache/` that `prime` itself moves.

const UPSTREAM_T0: &str = "2026-08-10T12:00Z";

/// A task file written whole, so every stamp is the test's.
fn upstream_task(repo: &Path, id: &str, status: &str, extra: &str, log: &[&str]) {
    let sub = if status == "done" {
        "docs/meshwork/archive"
    } else {
        "docs/meshwork"
    };
    let dir = repo.join(sub);
    std::fs::create_dir_all(&dir).unwrap();
    let entries = log
        .iter()
        .fold(String::new(), |all, line| all + "- " + line + "\n");
    let text = format!(
        "---\nid: {id}\ntitle: Task {id}\nstatus: {status}\n{extra}created: 2026-08-01\n---\n\n\
         ## log\n- 2026-08-01 created\n{entries}"
    );
    std::fs::write(dir.join(format!("{id}-task.md")), text).unwrap();
}

/// A close at `stamp`, as `close` writes it.
fn upstream_closed(repo: &Path, id: &str, extra: &str, stamp: &str) {
    let line = format!("{stamp} open\u{2192}done \u{2014} verify exit 0 @ abc1234");
    upstream_task(repo, id, "done", extra, &[&line]);
}

/// Three stores and the registry naming them. `app` has live work waiting
/// on `lib` and none waiting on `misc`. `lib` closed four tasks: one in
/// the window that nothing links, one `app` relates to, one that itself
/// relates to `app`, and one before the window. `misc` closed one.
fn upstream_portfolio() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let names = ["app", "lib", "misc"];
    for name in names {
        let repo = dir.path().join(name);
        std::fs::create_dir_all(&repo).unwrap();
        git(&repo, &["init", "-q"]);
        init_store(&repo);
    }
    let registry: Vec<String> = names
        .iter()
        .map(|n| format!("[[repo]]\nname = \"{n}\"\nremote = \"git@github.com:example/{n}.git\"\n\n"))
        .collect();
    let paths: Vec<String> = names
        .iter()
        .map(|n| format!("{n} = \"{}\"\n", dir.path().join(n).display()))
        .collect();
    let portfolio = dir.path().join("portfolio");
    std::fs::create_dir_all(&portfolio).unwrap();
    std::fs::write(portfolio.join("repos.toml"), registry.concat()).unwrap();
    std::fs::write(
        portfolio.join("repos.local.toml"),
        format!("[paths]\n{}", paths.concat()),
    )
    .unwrap();

    let (app, lib, misc) = (
        dir.path().join("app"),
        dir.path().join("lib"),
        dir.path().join("misc"),
    );
    upstream_task(&app, "ap-need001", "open", "needs: [lib#li-open001]\n", &[]);
    upstream_task(&app, "ap-rel0001", "open", "relates: [lib#li-done002]\n", &[]);
    upstream_task(&lib, "li-open001", "open", "", &[]);
    upstream_closed(&lib, "li-done001", "", "2026-08-09T10:00Z");
    upstream_closed(&lib, "li-done002", "", "2026-08-08T10:00Z");
    upstream_closed(&lib, "li-done003", "", "2026-08-02T10:00Z");
    upstream_closed(
        &lib,
        "li-done004",
        "relates: [app#ap-need001]\n",
        "2026-08-09T11:00Z",
    );
    upstream_closed(&misc, "mi-done001", "", "2026-08-09T09:00Z");
    dir
}

fn upstream_at(dir: &Path, name: &str, stamp: &str) -> Command {
    let mut c = meshwork(&dir.join(name));
    c.env("MESHWORK_PORTFOLIO", dir.join("portfolio"));
    c.env("MESHWORK_TODAY", stamp);
    c
}

/// The digest's upstream line at `stamp`, when it prints one.
fn upstream_line(dir: &Path, name: &str, stamp: &str) -> Option<String> {
    let text = stdout_of(&upstream_at(dir, name, stamp).arg("prime").assert().success());
    text.lines()
        .find(|l| l.starts_with("- upstream"))
        .map(str::to_string)
}

/// The weather line counts what the waited-on repos closed since the last
/// look, each look moves the bookmark, and a bookmark that cannot be used
/// gives way to the window.
#[test]
fn upstream_closures_view_and_bookmark() {
    let dir = upstream_portfolio();
    let lib = dir.path().join("lib");
    let seen = dir.path().join("app/docs/meshwork/.cache/upstream-seen");
    let bookmark = || std::fs::read_to_string(&seen).unwrap().trim().to_string();
    let line = |stamp: &str| upstream_line(dir.path(), "app", stamp);

    // No bookmark yet: the window is the stats window, and `misc`'s
    // closure is not counted — nothing here waits on `misc`.
    assert_eq!(
        line(UPSTREAM_T0).as_deref(),
        Some("- upstream 7d: closed 1 with no edge here \u{b7} lib 1")
    );
    assert_eq!(bookmark(), UPSTREAM_T0);

    // Nothing closed since that look: no line, and the look still moves.
    assert_eq!(line("2026-08-10T13:00Z"), None);
    assert_eq!(bookmark(), "2026-08-10T13:00Z");

    // A closure after the bookmark is the only one counted.
    upstream_closed(&lib, "li-done005", "", "2026-08-10T13:30Z");
    assert_eq!(
        line("2026-08-10T14:00Z").as_deref(),
        Some("- upstream since 2026-08-10T13:00Z: closed 1 with no edge here \u{b7} lib 1")
    );

    // `--json` is a look like any other.
    upstream_closed(&lib, "li-done006", "", "2026-08-10T14:30Z");
    let v = json_of(
        &upstream_at(dir.path(), "app", "2026-08-10T15:00Z")
            .args(["prime", "--json"])
            .assert()
            .success(),
    );
    assert_eq!(
        v["data"]["upstream"],
        serde_json::json!({ "since": "2026-08-10T14:00Z", "bookmarked": true, "closed": 1,
            "repos": [{ "repo": "lib", "closed": 1 }] })
    );
    assert_eq!(bookmark(), "2026-08-10T15:00Z");

    // A bookmark that names no instant, or one later than now, gives way
    // to the window: all three unlinked closures in it.
    let whole = Some("- upstream 7d: closed 3 with no edge here \u{b7} lib 3");
    std::fs::write(&seen, "last tuesday\n").unwrap();
    assert_eq!(line("2026-08-10T16:00Z").as_deref(), whole);
    std::fs::write(&seen, "2026-09-01T00:00Z\n").unwrap();
    assert_eq!(line("2026-08-10T17:00Z").as_deref(), whole);
    assert_eq!(bookmark(), "2026-08-10T17:00Z");
}

/// The view over the union: a row per closure nothing here links to,
/// `waited_on` saying whether live work here waits on the closing repo.
/// A single-repo load has no other store to read and holds no rows.
#[test]
fn upstream_closures_view_and_bookmark_rows() {
    let dir = upstream_portfolio();
    let union = stdout_of(
        &upstream_at(dir.path(), "app", UPSTREAM_T0)
            .args([
                "portfolio",
                "q",
                "SELECT repo, gid, up_repo, id, closed_at, closed, waited_on FROM upstream \
                 WHERE repo = 'app' ORDER BY gid",
            ])
            .assert()
            .success(),
    );
    let rows: Vec<&str> = union.lines().filter(|l| l.starts_with("app |")).collect();
    assert_eq!(
        rows,
        [
            "app | lib#li-done001 | lib | li-done001 | 2026-08-09T10:00:00 | 2026-08-09T10:00Z | true",
            "app | misc#mi-done001 | misc | mi-done001 | 2026-08-09T09:00:00 | 2026-08-09T09:00Z | false",
        ],
        "{union}"
    );

    // `closed` takes a stamp as the store writes it and as the line prints
    // it: the bound is text, and the later closure alone is at or past it.
    let since = stdout_of(
        &upstream_at(dir.path(), "app", UPSTREAM_T0)
            .args([
                "portfolio",
                "q",
                "SELECT gid FROM upstream WHERE repo = 'app' AND closed >= '2026-08-09T10:00Z'",
            ])
            .assert()
            .success(),
    );
    assert!(since.contains("lib#li-done001"), "{since}");
    assert!(!since.contains("mi-done001"), "{since}");

    // `lib` waits on nobody: it sees `misc`'s closure, never as waited on.
    let lib_rows = || {
        stdout_of(
            &upstream_at(dir.path(), "lib", UPSTREAM_T0)
                .args([
                    "portfolio",
                    "q",
                    "SELECT gid, waited_on FROM upstream WHERE repo = 'lib' ORDER BY gid",
                ])
                .assert()
                .success(),
        )
    };
    let lib = lib_rows();
    assert!(lib.contains("misc#mi-done001 | false"), "{lib}");
    assert!(!lib.contains("| true"), "{lib}");

    // An ask is waiting too: with a live ask addressed to `misc`, that
    // closure is one `lib` waits on, in the view and in the look.
    upstream_task(&dir.path().join("lib"), "li-ask0001", "open", "to: misc\n", &[]);
    let asked = lib_rows();
    assert!(asked.contains("misc#mi-done001 | true"), "{asked}");
    assert_eq!(
        upstream_line(dir.path(), "lib", UPSTREAM_T0).as_deref(),
        Some("- upstream 7d: closed 1 with no edge here \u{b7} misc 1")
    );

    let local = stdout_of(
        &upstream_at(dir.path(), "app", UPSTREAM_T0)
            .args(["q", "SELECT count(*) AS n FROM upstream"])
            .assert()
            .success(),
    );
    assert!(local.contains("n\n0\n"), "{local}");
}

/// Where there is nothing to report the digest says nothing: a store that
/// waits on nobody prints no line, and with no registry there was no look,
/// so no bookmark is written either.
#[test]
fn upstream_closures_view_and_bookmark_quiet() {
    let dir = upstream_portfolio();
    assert_eq!(upstream_line(dir.path(), "lib", UPSTREAM_T0), None);
    assert_eq!(upstream_line(dir.path(), "misc", UPSTREAM_T0), None);

    let app = dir.path().join("app");
    let alone = stdout_of(
        &meshwork(&app)
            .env("MESHWORK_TODAY", UPSTREAM_T0)
            .arg("prime")
            .assert()
            .success(),
    );
    assert!(!alone.contains("- upstream"), "{alone}");
    assert!(
        !app.join("docs/meshwork/.cache/upstream-seen").exists(),
        "no union was read, so nothing was looked at"
    );
    let v = json_of(
        &meshwork(&app)
            .env("MESHWORK_TODAY", UPSTREAM_T0)
            .args(["prime", "--json"])
            .assert()
            .success(),
    );
    assert!(v["data"]["upstream"].is_null(), "{v}");
}
