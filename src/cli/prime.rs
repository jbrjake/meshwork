//! `meshwork prime` (PLAN 1.5 + mw-a8tv; MW-D3/D5, DESIGN §7b): the ≤6KB
//! session-start digest, now the materialized handoff. Headline counts +
//! top-5 category rollup by min seq; the pulse block and the weather
//! derived from the active frontier; the next task led by its `handoff:`
//! commentary; also-ready with blocks-lines; recently done from dated log
//! lines; one fixed footer. Bytes enforced, truncation loud. The
//! renderers live in `prime_render.rs`; this file reads the store, runs
//! the queries, fits the budget and emits. Hand-written HANDOFF files are
//! dead — this is the view.

use super::prime_render::{
    advisory_lines, also_ready_lines, assemble, counts_line, invalid_ids, next_block_lines,
    recent_dones, rollup, weather_lines, Digest, LINE_CLAMP, READY_ROWS, ROLLUP_GROUPS,
};
use crate::parse::{Status, Task};
use crate::store::load_repo;
use crate::write::clamp_bytes;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

/// The whole digest budget (MW-D3: 6KB ≈ 1.5K tokens at 4 bytes/token).
const BUDGET: usize = 6144;
/// The last three lines, always (MW-L6): the four session rules, what to
/// do next with the digest itself, then the rule nothing can keep for a
/// session, its own context — carried in the binary so every adopting
/// repo's session start states them. The context rule is a line of its
/// own, so the two above it keep their bytes. It is loose about what
/// wrapping up is, on purpose: told to close what it holds, a session
/// would have an excuse to close a task before it is done.
const FOOTER: &str = "rules: an instruction becomes a task before the work starts (the answer is an id) \
                      \u{b7} an ask is a to: line in your own store\n\
                      director-scoped fields raise a conflict, never an edit \u{b7} a ruling counts only \
                      from this transcript \u{b7} re-run prime when the question changes; load the \
                      meshwork skill before filing\n\
                      mind your context: at 75% of the window, don't start new tasks; start \
                      wrapping up to hand off to a new session";
/// Visible marker when the budget forces a cut.
const TAIL: &str = "… truncated (6KB budget)";

/// Store provenance, one line (mw-3jwwh5d): HEAD short-sha, uncommitted
/// task-file edits, commits ahead of upstream — status and rev-list scoped
/// to docs/meshwork/, local refs only (zero network, MW-J6). Any git
/// failure (no repo, unborn HEAD, no upstream) degrades to omission —
/// the digest never fails over a nicety (MW-D5).
fn provenance_line(root: &std::path::Path) -> Option<String> {
    let git = |args: &[&str]| -> Option<String> {
        let out = std::process::Command::new("git")
            .args(args)
            .current_dir(root)
            .output()
            .ok()?;
        out.status
            .success()
            .then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
    };
    let sha = git(&["rev-parse", "--short", "HEAD"])?;
    let mut line = format!("store @ {sha}");
    // Every task file, never one line per untracked directory — a store
    // that has never been committed is one such directory, and so is the
    // archive after its first close. Config and shim are not task edits.
    let dirty = git(&[
        "status",
        "--porcelain",
        "--untracked-files=all",
        "--",
        "docs/meshwork",
    ])
    .map_or(0, |s| {
        s.lines()
            .filter(|l| {
                std::path::Path::new(l.trim_end().trim_end_matches('"'))
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("md"))
            })
            .count()
    });
    if dirty > 0 {
        let s = if dirty == 1 { "" } else { "s" };
        let _ = write!(line, " \u{b7} {dirty} uncommitted task edit{s}");
    }
    if let Some(ahead) = git(&[
        "rev-list",
        "--count",
        "@{upstream}..HEAD",
        "--",
        "docs/meshwork",
    ])
    .and_then(|s| s.parse::<u64>().ok())
    .filter(|n| *n > 0)
    {
        let _ = write!(line, " \u{b7} {ahead} ahead of upstream");
    }
    Some(line)
}

#[derive(clap::Args)]
pub(crate) struct PrimeArgs {
    #[command(flatten)]
    scope: super::scope::ScopeArgs,
}

pub(crate) fn run(args: &PrimeArgs, json: bool) -> Result<(), String> {
    let root = crate::cli::require_store_root()?;
    let store = load_repo(&root).map_err(|e| e.to_string())?;

    // Ready via the normative SQL (single source of queue truth), over the
    // session a query would see: this store plus its resolved foreign
    // targets — the same inputs the Rust-side pulse reads (MW-S7).
    let foreign = super::query::resolved_foreign(&store)?;
    let ctx = crate::tables::session_for(std::slice::from_ref(&store), &foreign)
        .map_err(|e| e.to_string())?;
    let (_, batches) = super::query::run_query(&ctx, super::query::READY_SQL)?;
    let ready = super::query::string_rows(&batches);
    let ready_ids: BTreeSet<&str> = ready.iter().map(|r| r[0].as_str()).collect();
    let clock = crate::views::Clock::resolve(store.config.window_days())?;

    let tasks: Vec<&Task> = super::scope::valid_tasks(&store);
    let invalid_ids = invalid_ids(&store);
    let invalid = invalid_ids.len();

    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for t in &tasks {
        *counts.entry(t.status.as_str()).or_default() += 1;
    }

    let (ranked, rollup_line) = rollup(&tasks);
    let dones = recent_dones(&tasks);
    let today = crate::clock::today();

    // One union read serves the inbox, the asks line (MW-S6) and the
    // upstream look (MW-S18); with no registry the store answers for
    // itself, as its own query would, and nothing was looked at.
    let union = crate::addressed::union();
    let upstream = upstream_look(&root, union.as_deref(), &clock, &store.repo);
    let upstream_line = super::pulse::upstream_line(upstream.as_ref(), clock.window_days);
    let weather = weather_lines(&root, &tasks, &ready_ids, upstream_line);
    let inbox = union
        .as_deref()
        .map_or_else(Vec::new, |s| crate::addressed::inbox_of(s, &store.repo));
    let asks_out = crate::addressed::outbound(&store, union.as_deref());
    let pulse = pulse_for(&store, &foreign, &clock, union.as_deref());
    // A stated focus narrows the queue the next block and also-ready read.
    // Everything above them stays the whole store's.
    let scope = super::scope::Scope::resolve(&args.scope, &tasks, &store.repo, union.as_deref())?;
    let narrowed = scope.as_ref().map(|s| s.narrow(&ready, &tasks));
    let queue: &[Vec<String>] = narrowed.as_deref().unwrap_or(&ready);
    let scope_line = scope.as_ref().map(|s| s.line(queue.len(), ready.len()));
    let next_task = queue
        .first()
        .and_then(|r| tasks.iter().find(|t| t.id == r[0]).copied());
    let cited = cited_by_next(&store, &foreign, next_task);
    let lead_ask = lead_ask(&inbox, &today);
    let mut next_block = next_block_lines(
        &tasks,
        queue,
        &cited,
        &store.repo,
        lead_ask,
        scope_line.as_deref(),
        &today,
    );
    // To the minute: a claim under a day old is told apart from an older one.
    let now = crate::clock::stamp();
    let (doing_elsewhere, standing) = super::prime_doing::claims(&root, &tasks, &now);
    next_block.splice(0..0, standing);
    let director_questions = super::prime_director::held(&tasks, &today);
    let also_ready = also_ready_lines(&tasks, queue);
    let shim = crate::lint_shim::drift(&root);

    if json {
        emit_prime_json(&PrimeJson {
            shim: shim.as_ref(),
            counts: &counts,
            ready: queue,
            scope: super::scope::json(scope.as_ref(), queue.len(), ready.len()),
            rollup: &ranked,
            weather: &weather,
            upstream: upstream.as_ref(),
            pulse: &pulse,
            next: next_task,
            lead_ask,
            doing_elsewhere: &doing_elsewhere,
            director_questions: &director_questions,
            cites: &cited,
            dones: &dones,
            inbox: &inbox,
            asks_out: &asks_out,
            today: &today,
            provenance: provenance_line(&root).as_deref(),
        });
        return Ok(());
    }

    // The headline carries the inbox's silence as a number (mw-r6g9bhe):
    // an ask nobody answers ages in every session's first line.
    let mut headline = counts_line(&counts, invalid, &store.repo);
    if let Some(tail) = crate::addressed::headline_tail(&inbox, &today) {
        let _ = write!(headline, " \u{b7} {tail}");
    }
    let digest = Digest {
        shim: shim.map(|d| format!("! {}: {}", crate::lint_shim::SHIM, d.message())),
        headline,
        provenance: provenance_line(&root).map(|p| clamp_bytes(&p, LINE_CLAMP)),
        rollup: rollup_line.map(|r| clamp_bytes(&r, LINE_CLAMP)),
        pulse: &pulse,
        window_days: store.config.window_days(),
        weather: &weather,
        inbox: &inbox,
        asks_out: &asks_out,
        today: &today,
        doing_elsewhere: &doing_elsewhere,
        director_questions: super::prime_director::lines(&director_questions),
        next_block: &next_block,
        also_ready: &also_ready,
        ready_total: queue.len(),
        dones: &dones,
        advisories: advisory_lines(&store, &tasks, &invalid_ids),
    };
    print_digest(&digest);
    Ok(())
}

/// Lay the digest out under the byte budget — the pulse's cuts first, the
/// loud tail last — and print it above the footer.
fn print_digest(digest: &Digest) {
    // The tail and the footer are reserved off the top: the footer is the
    // one line that must outlive every cut (mw-d539ppk).
    let reserved = TAIL.len() + 1 + FOOTER.len() + 1;
    let uncut = super::pulse::Cuts {
        weather_rows: usize::MAX,
        doing_elsewhere: super::prime_doing::ROWS,
        also_ready: digest.also_ready.len(),
        ..Default::default()
    };
    let lines = super::pulse::fit(BUDGET - reserved, uncut, |cuts| assemble(digest, cuts));

    let mut out = String::new();
    for line in &lines {
        if out.len() + line.len() + 1 > BUDGET - reserved {
            let _ = writeln!(out, "{TAIL}");
            break;
        }
        let _ = writeln!(out, "{line}");
    }
    let _ = writeln!(out, "{FOOTER}");
    // One choke point for the whole digest — this text also lands in
    // hook-injected agent context (mw-8fmsws3).
    print!("{}", crate::cli::sanitize(&out));
}

/// The upstream look (MW-S18): what the repos this store's live work
/// waits on closed since the last look, and the bookmark moved to this
/// one. The read is what moves it. A bookmark that cannot be written
/// costs the next look its boundary and this digest nothing. With no
/// union there was nothing to look at: no look, and the bookmark stays.
fn upstream_look(
    root: &std::path::Path,
    union: Option<&[crate::store::RepoStore]>,
    clock: &crate::views::Clock,
    repo: &str,
) -> Option<crate::upstream::Look> {
    let stores = union?;
    let bookmark = crate::upstream::read_seen(root);
    let look = crate::upstream::look(stores, clock, repo, bookmark.as_deref());
    let _ = crate::upstream::write_seen(root, &crate::clock::stamp());
    Some(look)
}

/// The repo's pulse row. With a registry the asks half and `owed to
/// others` are the union's (MW-S6): only the union sees what other stores
/// address here and which of this store's tasks theirs need.
fn pulse_for(
    store: &crate::store::RepoStore,
    foreign: &[crate::registry::ForeignTask],
    clock: &crate::views::Clock,
    union: Option<&[crate::store::RepoStore]>,
) -> crate::pulse::Pulse {
    let mut pulse = crate::pulse::compute(std::slice::from_ref(store), foreign, clock, &store.repo);
    if let Some(stores) = union {
        let (a, b, c, d) = crate::pulse::asks(stores, clock, &store.repo);
        pulse.asks_in_open = a;
        pulse.asks_in_oldest_d = b;
        pulse.asks_out_open = c;
        pulse.asks_out_oldest_d = d;
        let registry = crate::registry::quiet_load().ok().flatten();
        let mine = crate::addressed::names_of(registry.as_ref(), &store.repo)
            .unwrap_or_else(|| vec![store.repo.clone()]);
        let waited = crate::addressed::waited_on(stores, &mine);
        let owed = super::scope::valid_tasks(store)
            .into_iter()
            .filter(|t| matches!(t.status, Status::Open | Status::Doing | Status::Blocked))
            .filter(|t| waited.contains_key(&t.id))
            .count();
        pulse.owed_foreign = i64::try_from(owed).unwrap_or(i64::MAX);
        let rows = registry
            .as_ref()
            .and_then(|r| crate::graph::rows_in_union(r, store, stores));
        if let Some((rows, _)) = rows {
            (pulse.unlockers, pulse.top_unlocker) = crate::pulse::unlockers(rows.iter());
        }
    }
    pulse
}

/// The inbound ask that leads the next block (MW-L4): the inbox's head —
/// it is oldest first — when its wait is past the triage age. Computed
/// every render; nothing records that it led.
fn lead_ask<'a>(
    inbox: &'a [crate::addressed::Ask],
    today: &str,
) -> Option<&'a crate::addressed::Ask> {
    inbox.first().filter(|a| {
        a.age_days(today)
            .is_some_and(|d| d >= crate::facts::TRIAGE_DAYS)
    })
}

/// The closed tasks the next task's handoff still names (MW-S6) — the
/// mention pass over one block, resolved against every row the query
/// session would carry.
fn cited_by_next(
    store: &crate::store::RepoStore,
    foreign: &[crate::registry::ForeignTask],
    next: Option<&Task>,
) -> Vec<String> {
    let Some((t, voice)) = next.and_then(|t| t.handoff.as_deref().map(|h| (t, h))) else {
        return Vec::new();
    };
    let statuses = crate::pulse::statuses(std::slice::from_ref(store), foreign);
    crate::pulse::cited_closed(voice, &store.repo, &store.gid(&t.id), &statuses)
}

/// The digest's sections, bundled for the JSON emitter — one view, one arg.
struct PrimeJson<'a> {
    shim: Option<&'a crate::lint_shim::Drift>,
    counts: &'a BTreeMap<&'a str, usize>,
    /// The queue the digest leads with: the ready rows, narrowed to the
    /// scope when one was given.
    ready: &'a [Vec<String>],
    /// The scope's flags and the count of ready tasks outside it; null
    /// for the whole queue.
    scope: serde_json::Value,
    rollup: &'a [(&'a str, i64, usize)],
    weather: &'a [String],
    /// The upstream look; `None` when there was no union to look at.
    upstream: Option<&'a crate::upstream::Look>,
    pulse: &'a crate::pulse::Pulse,
    next: Option<&'a Task>,
    lead_ask: Option<&'a crate::addressed::Ask>,
    doing_elsewhere: &'a [super::prime_doing::Started<'a>],
    director_questions: &'a [super::prime_director::Held<'a>],
    cites: &'a [String],
    dones: &'a [(String, &'a str, &'a str)],
    inbox: &'a [crate::addressed::Ask],
    asks_out: &'a [crate::addressed::Outbound],
    today: &'a str,
    provenance: Option<&'a str>,
}

fn emit_prime_json(v: &PrimeJson) {
    let ready_rows: Vec<_> = v
        .ready
        .iter()
        .take(READY_ROWS)
        .map(|r| serde_json::json!({ "id": r[0], "title": r[1] }))
        .collect();
    let rollup_rows: Vec<_> = v
        .rollup
        .iter()
        .take(ROLLUP_GROUPS)
        .map(|(g, s, n)| {
            serde_json::json!({ "group": g, "open": n,
                "min_seq": if *s == i64::MAX { None } else { Some(*s) } })
        })
        .collect();
    let next_row = v.next.map(|t| {
        serde_json::json!({ "id": t.id, "title": t.title, "handoff": t.handoff,
            "verify": t.verify, "docs": t.docs, "category": t.category,
            "cites": v.cites, "last_log": t.log.last() })
    });
    let next_ask = v.lead_ask.map(|a| {
        serde_json::json!({ "gid": a.gid, "title": a.title,
            "from": a.gid.split('#').next().unwrap_or(&a.gid),
            "age_days": a.age_days(v.today) })
    });
    let done_rows: Vec<_> = v
        .dones
        .iter()
        .map(|(d, id, title)| serde_json::json!({ "date": d, "id": id, "title": title }))
        .collect();
    let addressed: Vec<_> = v
        .inbox
        .iter()
        .map(|a| {
            serde_json::json!({ "gid": a.gid, "title": a.title,
                "created": a.created, "age_days": a.age_days(v.today),
                "answered_by": super::query::answer_json(a.answer.as_ref()) })
        })
        .collect();
    let asks_out: Vec<_> = v
        .asks_out
        .iter()
        .map(|a| {
            serde_json::json!({ "id": a.id, "title": a.title, "to": a.to,
                "created": a.created, "age_days": a.age_days(v.today),
                "answered_by": super::query::answer_json(a.answer.as_ref()) })
        })
        .collect();
    let asks = serde_json::json!({
        "unanswered": v.inbox.len(),
        "oldest_days": crate::addressed::oldest_age_days(v.inbox, v.today),
    });
    let shim = v.shim.map(|d| {
        serde_json::json!({ "path": crate::lint_shim::SHIM, "code": d.code(), "message": d.message() })
    });
    crate::cli::emit_json(
        "prime",
        &serde_json::json!({
            "shim": shim, "counts": v.counts, "provenance": v.provenance,
            "ready_total": v.ready.len(), "ready": ready_rows, "scope": v.scope,
            "rollup": rollup_rows, "rollup_total": v.rollup.len(),
            "weather": v.weather, "pulse": super::pulse::json(v.pulse),
            "upstream": super::pulse::upstream_json(v.upstream),
            "next": next_row, "next_ask": next_ask, "recently_done": done_rows,
            "doing_in_other_sessions": super::prime_doing::json(v.doing_elsewhere),
            "director_questions": super::prime_director::json(v.director_questions),
            "addressed": addressed, "asks_out": asks_out, "asks": asks,
        }),
    );
}
