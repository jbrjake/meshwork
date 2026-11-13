//! `ready` + `q` (PLAN 0.8): canned verbs are frozen SQL over the in-memory
//! tables (DESIGN §5 — the `ready` text is normative for MW-B6); `q` is the
//! same session, raw (MW-C1). Listings cap at 20 with an explicit marker
//! (MW-D2).

use datafusion::arrow::array::{Array, BooleanArray, Float64Array, Int64Array, StringArray};
use datafusion::arrow::datatypes::DataType;
use datafusion::arrow::record_batch::RecordBatch;
use datafusion::arrow::util::display::array_value_to_string;
use datafusion::prelude::SessionContext;

#[derive(clap::Args)]
pub(crate) struct ReadyArgs {
    /// Show every ready task instead of the first 20.
    #[arg(long)]
    all: bool,
}

#[derive(clap::Args)]
#[command(after_help = schema_help())]
pub(crate) struct QArgs {
    /// SQL over tasks / edges / labels / comments / log / repos / covers.
    sql: String,
}

/// The queryable tables with their columns, and the shape `--json`
/// wraps rows in — the help text, so the graph is discoverable from
/// `q --help` rather than from `SELECT *` archaeology (mw-myas0dd).
fn schema_help() -> String {
    use std::fmt::Write as _;
    let mut out = String::from("Tables (columns in projection order):\n");
    for (table, columns) in crate::tables::SCHEMA {
        let _ = writeln!(out, "  {table:<9} {}", columns.join(", "));
    }
    out.push_str("\nAlso answered when a query names one (SELECT * never carries them):\n");
    for n in &crate::reached_for::NAMES {
        let names: Vec<String> = n
            .tables
            .iter()
            .map(|table| format!("{table}.{}", n.name))
            .collect();
        let _ = writeln!(out, "  {} — {}", names.join(", "), n.reads);
    }
    let _ = writeln!(
        out,
        "\nViews (the derived projection, columns and derivations in FORMAT.md §Views):\n  {}",
        crate::views::VIEWS.join(", ")
    );
    out.push_str(
        "\nRows are strings; NULL renders empty. With --json the result is the standard \
         envelope, rows under data.rows:\n  {\"meshwork\": {\"version\": …, \"schema\": …}, \
         \"verb\": \"q\", \"data\": {\"columns\": [...], \"rows\": [[...], ...]}}",
    );
    out
}

/// Rows a listing shows by default (MW-D2).
pub(crate) const LISTING_CAP: usize = 20;
/// Incoming and outgoing asks stay a footnote each, never a second
/// worklist (MW-D2 spirit).
const ADDRESSED_CAP: usize = 5;

/// The normative `ready` SQL (DESIGN §5, MW-B6) minus its `LIMIT 20`: the
/// cap is applied at render time because the `… and N more` marker needs
/// the true total (MW-D2). Semantics are otherwise verbatim — including
/// the `addressed_to` clause: an ask is owed by its addressee, not worked
/// here (MW-L5).
pub(crate) const READY_SQL: &str = "\
SELECT t.id, t.title, t.claimed_by, t.verify FROM tasks t
WHERE t.status = 'open'
  AND t.addressed_to IS NULL
  AND NOT EXISTS (
    SELECT 1 FROM edges e
    LEFT JOIN tasks d ON e.dst_gid = d.gid
    WHERE e.src_gid = t.gid AND e.kind = 'needs'
      AND (d.status IS NULL OR d.status NOT IN ('done','dropped')))
  AND NOT EXISTS (
    SELECT 1 FROM edges c JOIN tasks ch ON c.src_gid = ch.gid
    WHERE c.dst_gid = t.gid AND c.kind = 'parent'
      AND ch.status IN ('open','doing','blocked'))
ORDER BY coalesce(t.seq, 999999), t.created";

/// Session over the current repo's store — the same single pipeline the
/// portfolio unions (MW-G3). Cross-repo `needs` targets resolve through
/// the registry by direct file lookup (mw-k7r5); only TERMINAL statuses
/// inject (a done/dropped dep is satisfied — the one delta the frozen
/// predicate needs; anything else already blocks conservatively as NULL,
/// and an injected open task would leak into listings).
pub(crate) fn local_session() -> Result<(SessionContext, String), String> {
    let (ctx, store, _) = local_session_inner()?;
    Ok((ctx, store.repo))
}

/// [`local_session`] keeping the parsed store — for verbs that also read
/// what the projection does not carry (the outbound asks' answer state).
pub(crate) fn local_session_store() -> Result<(SessionContext, crate::store::RepoStore), String> {
    let (ctx, store, _) = local_session_inner()?;
    Ok((ctx, store))
}

/// The `q` session: the six tables plus, when the query names one, `clock`
/// and the thirteen views (MW-S1), the window from `[stats] window_days`
/// (MW-S5). Registration plans every view body, so a query over the six
/// tables alone never pays for it.
pub(crate) fn query_session(sql: &str) -> Result<(SessionContext, String), String> {
    let (ctx, store, window_days) = local_session_inner()?;
    if crate::views::mentioned(sql) {
        let clock = crate::views::Clock::resolve(window_days)?;
        crate::views::register_blocking(&ctx, &clock, sql)?;
    }
    Ok((ctx, store.repo))
}

fn local_session_inner() -> Result<(SessionContext, crate::store::RepoStore, i64), String> {
    let root = crate::cli::require_store_root()?;
    let store = crate::store::load_repo(&root).map_err(|e| e.to_string())?;
    let window_days = store.config.window_days();
    let foreign = resolved_foreign(&store)?;
    let ctx = crate::tables::session_for(std::slice::from_ref(&store), &foreign)
        .map_err(|e| e.to_string())?;
    Ok((ctx, store, window_days))
}

/// `{gid, status}` for an answer, or null — one JSON shape on every verb.
pub(crate) fn answer_json(answer: Option<&crate::addressed::Answer>) -> serde_json::Value {
    answer.map_or(
        serde_json::Value::Null,
        |a| serde_json::json!({ "gid": a.gid, "status": a.status.as_str() }),
    )
}

/// [`answer_json`] with the answerer's words under `said` — `asks` and
/// `show`, where the text is read; the gated digests carry the state alone.
pub(crate) fn answer_json_said(answer: Option<&crate::addressed::Answer>) -> serde_json::Value {
    let mut value = answer_json(answer);
    if let Some(a) = answer {
        value["said"] = a.said.as_ref().map_or(serde_json::Value::Null, |s| {
            serde_json::json!({
                "from": if s.handoff { "handoff" } else { "comment" },
                "date": s.date, "author": s.author, "text": s.text,
            })
        });
    }
    value
}

/// The store's cross-repo `needs` targets the registry resolves, every
/// status (mw-k7r5): `session_for` injects the terminal ones as rows and
/// resolves the edges of all of them. Shared with `prime`, whose
/// Rust-side pulse must see exactly what its query session sees.
pub(crate) fn resolved_foreign(
    store: &crate::store::RepoStore,
) -> Result<Vec<crate::registry::ForeignTask>, String> {
    let refs = crate::registry::foreign_refs(&[store]);
    if refs.is_empty() {
        return Ok(Vec::new());
    }
    let Some(registry) = crate::registry::quiet_load()? else {
        return Ok(Vec::new());
    };
    let loaded = std::iter::once(store.repo.as_str()).collect();
    Ok(crate::registry::resolve_foreign(&registry, &refs, &loaded))
}

type QueryRows = (Vec<String>, Vec<RecordBatch>);

async fn execute(ctx: &SessionContext, sql: &str) -> datafusion::error::Result<QueryRows> {
    let df = ctx.sql(sql).await?;
    let columns = df
        .schema()
        .fields()
        .iter()
        .map(|f| f.name().clone())
        .collect();
    let batches = df.collect().await?;
    Ok((columns, batches))
}

fn block_on<T>(
    work: impl std::future::Future<Output = datafusion::error::Result<T>>,
) -> Result<T, String> {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| e.to_string())?;
    // A failing query names every queryable table — the graph must be
    // discoverable from the error, not archaeology (mw-0ssk8dg) — and,
    // first, where the refused name lives when it lives somewhere.
    rt.block_on(work).map_err(|e| {
        let mut refusal = e.to_string();
        if let Some(line) = super::query_hints::pointing_line(&e) {
            // The engine guesses a function by spelling (`array_concat` for
            // `group_concat`); with the right one in hand its guess goes.
            if let Some(guess) = refusal.find("\nDid you mean") {
                refusal.truncate(guess);
            }
            refusal.push_str("\n  ");
            refusal.push_str(line);
        }
        format!(
            "{refusal}\n  queryable tables: {} (columns: q --help)\n  views: {} (FORMAT.md §Views)",
            crate::tables::TABLES.join(", "),
            crate::views::VIEWS.join(", ")
        )
    })
}

/// Execute SQL, returning column names + batches (schema survives empty
/// results). Shared with `portfolio` — same pipeline, N stores (MW-G3).
pub(crate) fn run_query(ctx: &SessionContext, sql: &str) -> Result<QueryRows, String> {
    block_on(execute(ctx, sql))
}

/// [`run_query`] for SQL a person typed — `q`, `portfolio q`. The
/// projection plans it first, so a query that already works is planned
/// exactly as before; only when that refuses a reached-for name is the
/// query planned once more with those names in scope. Canned SQL never
/// comes this way: a name it gets wrong must fail, not resolve.
pub(crate) fn run_typed_query(ctx: &SessionContext, sql: &str) -> Result<QueryRows, String> {
    block_on(async {
        let refused = match execute(ctx, sql).await {
            Err(e) if crate::reached_for::refused_for_one(&e) => e,
            settled => return settled,
        };
        crate::reached_for::register(ctx).await?;
        match execute(ctx, sql).await {
            // With the names in scope the query broke some other way —
            // an ambiguity they introduced, say. The projection's own
            // refusal is the true one.
            Err(e) if !crate::reached_for::still_unknown(&e) => Err(refused),
            settled => settled,
        }
    })
}

/// Run SQL over the local store, rows as strings — for sibling verbs
/// (`blocked`, later `prime`) that share the canned-SQL pipeline.
pub(crate) fn sql_rows_local(sql: &str) -> Result<Vec<Vec<String>>, String> {
    let (ctx, _) = local_session()?;
    let (_, batches) = run_query(&ctx, sql)?;
    Ok(string_rows(&batches))
}

pub(crate) fn ready(args: &ReadyArgs, json: bool) -> Result<(), String> {
    let (ctx, store) = local_session_store()?;
    let repo = store.repo.clone();
    let (_, batches) = run_query(&ctx, READY_SQL)?;
    // One union read serves the inbox and the outbound asks' answer state;
    // with no registry the inbox is empty and the asks out are the store's
    // own files (MW-L5 needs no join).
    let union = crate::addressed::union();
    let inbox = union
        .as_deref()
        .map_or_else(Vec::new, |s| crate::addressed::inbox_of(s, &repo));
    let asks_out = crate::addressed::outbound(&store, union.as_deref());
    let today = crate::clock::today();
    let rows = string_rows(&batches);
    let total = rows.len();
    let cap = if args.all {
        total
    } else {
        LISTING_CAP.min(total)
    };

    if json {
        ready_json(&rows[..cap], total, &inbox, &asks_out, &today);
    } else {
        for row in &rows[..cap] {
            // An open task carrying a claim is a merge artifact — annotate,
            // never hide: claims are advisory (mw-tb6gdr9).
            let claim = if row[2].is_empty() {
                String::new()
            } else {
                format!("  [claimed: {}]", row[2])
            };
            // Verify-less capture stays visible AND loud (mw-6wdpz1b):
            // writing the done-test is the task's next action.
            let gap = if row[3].is_empty() {
                "  [needs-verify]"
            } else {
                ""
            };
            println!(
                "{}  {}{}{gap}",
                row[0],
                crate::cli::sanitize(&row[1]),
                crate::cli::sanitize(&claim)
            );
        }
        if total > cap {
            println!("… and {} more (use --all)", total - cap);
        }
        if total == 0 {
            println!("nothing ready");
        }
        print_asks_out(&asks_out, args.all, &today);
        // Incoming asks — the read-time join (mw-hfvtx0s). Foreign gids
        // appear ONLY here, labeled; the main list stays local-only.
        if !inbox.is_empty() {
            let shown = if args.all {
                inbox.len()
            } else {
                ADDRESSED_CAP.min(inbox.len())
            };
            println!("addressed to this repo ({}):", inbox.len());
            for a in inbox.iter().take(shown) {
                let age = a
                    .age_days(&today)
                    .map_or(String::new(), |d| format!("  ({d}d)"));
                println!(
                    "{}  {}{age}{}",
                    a.gid,
                    crate::cli::sanitize(&a.title),
                    crate::addressed::answered_suffix(a.answer.as_ref(), "  ")
                );
            }
            // The footnote names what lists the rest (mw-0a084qy) — a
            // count with nothing to run was never followed.
            if inbox.len() > shown {
                println!(
                    "… and {} more addressed (--all, or {})",
                    inbox.len() - shown,
                    crate::addressed::LIST_VERB
                );
            }
        }
    }
    Ok(())
}

/// The `ready --json` payload: the capped rows, the true total, the inbox
/// and this repo's asks out, each ask with its answer's state.
fn ready_json(
    rows: &[Vec<String>],
    total: usize,
    inbox: &[crate::addressed::Ask],
    asks_out: &[crate::addressed::Outbound],
    today: &str,
) {
    let shown: Vec<_> = rows
        .iter()
        .map(|r| {
            serde_json::json!({ "id": r[0], "title": r[1],
                "claimed_by": (!r[2].is_empty()).then(|| r[2].clone()),
                "needs_verify": r[3].is_empty() })
        })
        .collect();
    let addressed: Vec<_> = inbox
        .iter()
        .map(|a| {
            serde_json::json!({ "gid": a.gid, "title": a.title,
                "answered_by": answer_json(a.answer.as_ref()) })
        })
        .collect();
    let out: Vec<_> = asks_out
        .iter()
        .map(|a| {
            serde_json::json!({ "id": a.id, "title": a.title, "to": a.to,
                "created": a.created, "age_days": a.age_days(today),
                "answered_by": answer_json(a.answer.as_ref()) })
        })
        .collect();
    crate::cli::emit_json(
        "ready",
        &serde_json::json!({ "total": total, "rows": shown, "addressed": addressed,
            "asks_out": out }),
    );
}

/// This repo's own asks — owed elsewhere, listed apart from the worklist
/// (MW-L5): addressee, age, and the answering task with its status.
fn print_asks_out(asks_out: &[crate::addressed::Outbound], all: bool, today: &str) {
    if asks_out.is_empty() {
        return;
    }
    let shown = if all {
        asks_out.len()
    } else {
        ADDRESSED_CAP.min(asks_out.len())
    };
    println!("asks out ({}):", asks_out.len());
    for a in asks_out.iter().take(shown) {
        let age = a
            .age_days(today)
            .map_or(String::new(), |d| format!("  ({d}d)"));
        println!(
            "{}  \u{2192} {}  {}{age}{}",
            a.id,
            crate::cli::sanitize(&a.to),
            crate::cli::sanitize(&a.title),
            crate::addressed::answered_suffix(a.answer.as_ref(), "  ")
        );
    }
    if asks_out.len() > shown {
        println!("… and {} more asks out (--all)", asks_out.len() - shown);
    }
}

pub(crate) fn q(args: &QArgs, json: bool) -> Result<(), String> {
    let (ctx, _) = query_session(&args.sql)?;
    let (columns, batches) = run_typed_query(&ctx, &args.sql)?;

    if json {
        crate::cli::emit_json("q", &q_payload(&columns, &batches));
    } else {
        print_q_text(&columns, &batches);
        // mw-48mzck9: a local `addressed_to` query that finds nothing was
        // usually looking for the inbox — which lives in the union.
        let rows: usize = batches.iter().map(RecordBatch::num_rows).sum();
        if rows == 0 && args.sql.to_ascii_lowercase().contains("addressed_to") {
            eprintln!(
                "note: addressed_to in this store is outbound — the asks this repo sends; \
                 the inbox is `meshwork prime` / `meshwork ready`, or `meshwork portfolio q` \
                 over the union"
            );
        }
    }
    Ok(())
}

/// The `q` JSON data shape — `{columns, rows}` with typed cells (MW-C3).
pub(crate) fn q_payload(columns: &[String], batches: &[RecordBatch]) -> serde_json::Value {
    let mut rows = Vec::new();
    for batch in batches {
        for row in 0..batch.num_rows() {
            rows.push(serde_json::Value::Array(
                (0..batch.num_columns())
                    .map(|col| cell_to_json(batch, col, row))
                    .collect(),
            ));
        }
    }
    serde_json::json!({ "columns": columns, "rows": rows })
}

/// The `q` text rendering: pipe-joined header, rows, count.
pub(crate) fn print_q_text(columns: &[String], batches: &[RecordBatch]) {
    println!("{}", columns.join(" | "));
    let rows = string_rows(batches);
    let n = rows.len();
    for row in rows {
        // Cells carry task text (title, body, handoff…) — render-safe
        // only (mw-8fmsws3).
        println!("{}", crate::cli::sanitize(&row.join(" | ")));
    }
    println!("({n} rows)");
}

pub(crate) fn string_rows(batches: &[RecordBatch]) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    for batch in batches {
        for row in 0..batch.num_rows() {
            rows.push(
                (0..batch.num_columns())
                    .map(|col| array_value_to_string(batch.column(col), row).unwrap_or_default())
                    .collect(),
            );
        }
    }
    rows
}

/// Typed JSON cell: strings, integers, floats, and bools survive as their
/// JSON types (MW-C3's stable shape); anything exotic renders as a string.
fn cell_to_json(batch: &RecordBatch, col: usize, row: usize) -> serde_json::Value {
    let array = batch.column(col);
    if array.is_null(row) {
        return serde_json::Value::Null;
    }
    match array.data_type() {
        DataType::Utf8 => array
            .as_any()
            .downcast_ref::<StringArray>()
            .map_or(serde_json::Value::Null, |a| a.value(row).into()),
        DataType::Int64 => array
            .as_any()
            .downcast_ref::<Int64Array>()
            .map_or(serde_json::Value::Null, |a| a.value(row).into()),
        DataType::Boolean => array
            .as_any()
            .downcast_ref::<BooleanArray>()
            .map_or(serde_json::Value::Null, |a| a.value(row).into()),
        DataType::Float64 => array
            .as_any()
            .downcast_ref::<Float64Array>()
            .map_or(serde_json::Value::Null, |a| a.value(row).into()),
        _ => array_value_to_string(array, row).unwrap_or_default().into(),
    }
}
