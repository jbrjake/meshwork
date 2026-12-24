//! The query session and `q` (PLAN 0.8): canned verbs are frozen SQL over
//! the in-memory tables (DESIGN §5 — the `ready` text here is normative for
//! MW-B6, and `ready.rs` and `prime.rs` both run it); `q` is the same
//! session, raw (MW-C1). Listings cap at 20 with an explicit marker
//! (MW-D2).

use datafusion::arrow::array::{Array, AsArray, BooleanArray, StringArray};
use datafusion::arrow::datatypes::{self as types, DataType};
use datafusion::arrow::record_batch::RecordBatch;
use datafusion::arrow::util::display::array_value_to_string;
use datafusion::prelude::SessionContext;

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
    out.push_str(
        "\nAlso answered when a query names one — on its own, never beside `*` \
         (SELECT * never carries them):\n",
    );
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
        "\nIn text every cell prints as a string and NULL prints empty. With --json cells \
         keep their types (numbers, booleans, null) in the standard envelope, rows under \
         data.rows:\n  {\"meshwork\": {\"version\": …, \"schema\": …}, \
         \"verb\": \"q\", \"data\": {\"columns\": [...], \"rows\": [[...], ...]}}",
    );
    out
}

/// Rows a listing shows by default (MW-D2).
pub(crate) const LISTING_CAP: usize = 20;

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
/// and the fourteen views (MW-S1), the window from `[stats] window_days`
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

/// [`query_session`] over a store other than the current repo's: a
/// sibling loaded through the registry, read and never written.
pub(crate) fn query_session_over(
    store: &crate::store::RepoStore,
    sql: &str,
) -> Result<SessionContext, String> {
    let foreign = resolved_foreign(store)?;
    let ctx = crate::tables::session_for(std::slice::from_ref(store), &foreign)
        .map_err(|e| e.to_string())?;
    if crate::views::mentioned(sql) {
        let clock = crate::views::Clock::resolve(store.config.window_days())?;
        crate::views::register_blocking(&ctx, &clock, sql)?;
    }
    Ok(ctx)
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

/// Plan `sql` as a read. The engine's default session runs whatever it is
/// handed — `COPY … TO` writes a file, `CREATE`/`DROP`/`INSERT` change the
/// session, `SET` reconfigures it — and `q` is a verb the skill grants
/// without a prompt, so SQL that reaches here is checked before any of it
/// runs. The projection's own views are registered on another path.
pub(super) async fn read_only(
    ctx: &SessionContext,
    sql: &str,
) -> datafusion::error::Result<datafusion::dataframe::DataFrame> {
    let reads = datafusion::execution::context::SQLOptions::new()
        .with_allow_ddl(false)
        .with_allow_dml(false)
        .with_allow_statements(false);
    let plan = ctx.state().create_logical_plan(sql).await?;
    if let Err(e) = reads.verify_plan(&plan) {
        let what = e.to_string();
        let what = what.rsplit("not supported: ").next().unwrap_or_default();
        return Err(datafusion::error::DataFusionError::Plan(format!(
            "q reads only: this SQL would write or change the session ({what}) — nothing ran"
        )));
    }
    ctx.execute_logical_plan(plan).await
}

async fn execute(ctx: &SessionContext, sql: &str) -> datafusion::error::Result<QueryRows> {
    let df = read_only(ctx, sql).await?;
    let columns = df
        .schema()
        .fields()
        .iter()
        .map(|f| f.name().clone())
        .collect();
    match df.collect().await {
        Ok(batches) => Ok((columns, batches)),
        Err(e) => Err(super::query_hints::outer_read(ctx, sql, e).await),
    }
}

fn block_on<T>(
    sql: &str,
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
        if let Some(line) = super::query_hints::pointing_line(&e, sql) {
            // The engine guesses a function by spelling (`array_concat` for
            // `group_concat`); with the right one in hand its guess goes.
            if let Some(guess) = refusal.find("\nDid you mean") {
                refusal.truncate(guess);
            }
            refusal.push_str("\n  ");
            refusal.push_str(&line);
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
    block_on(sql, execute(ctx, sql))
}

/// [`run_query`] for SQL a person typed — `q`, `portfolio q`. The
/// projection plans it first, so a query that already works is planned
/// exactly as before; only when that refuses a reached-for name is the
/// query planned once more with those names in scope. Canned SQL never
/// comes this way: a name it gets wrong must fail, not resolve.
pub(crate) fn run_typed_query(ctx: &SessionContext, sql: &str) -> Result<QueryRows, String> {
    block_on(sql, async {
        let refused = match execute(ctx, sql).await {
            Err(e) if crate::reached_for::refused_for_one(&e) => e,
            settled => return settled,
        };
        crate::reached_for::register(ctx).await?;
        match execute(ctx, sql).await {
            // With the names in scope the query broke some other way —
            // an ambiguity they introduced, say. The projection's own
            // refusal is the true one, unless what broke is a name a
            // subquery read from outside itself: that one was always there.
            // In scope, a name is a column like any other, so `*` carries
            // it and the query names it twice.
            Err(e) if e.to_string().contains("unique expression names") => {
                Err(beside_star(&refused))
            }
            Err(e)
                if !crate::reached_for::still_unknown(&e)
                    && !super::query_hints::is_outer_read(&e) =>
            {
                Err(refused)
            }
            settled => settled,
        }
    })
}

/// After a typed query has run: say on stderr what the engine read another
/// way than the query's author wrote it. Today that is a `SIMILAR TO`
/// pattern with the standard's wildcards. The rows are never changed, and
/// stdout stays what it was, so `--json` is still one document.
pub(crate) fn note_how_it_was_read(ctx: &SessionContext, sql: &str) {
    if !sql.to_ascii_lowercase().contains("similar") {
        return;
    }
    let notes = block_on(sql, async {
        Ok(super::query_hints::similar_to_notes(ctx, sql).await)
    });
    for note in notes.unwrap_or_default() {
        eprintln!("note: {}", crate::cli::sanitize(&note));
    }
}

/// The refusal for a reached-for name written beside `*`: the name is
/// real, so `No field named …` would be false; what to write is its
/// definition under an alias.
fn beside_star(refused: &datafusion::error::DataFusionError) -> datafusion::error::DataFusionError {
    let field = crate::reached_for::field_not_found(refused).unwrap_or_default();
    let reads = crate::reached_for::NAMES
        .iter()
        .find(|n| n.name == field)
        .map_or(field, |n| n.sql);
    datafusion::error::DataFusionError::Plan(format!(
        "`{field}` is answered on its own, never beside `*`: name the columns you want, \
         or write `{reads} AS {field}`"
    ))
}

/// Run SQL over the local store, rows as strings — for sibling verbs
/// (`blocked`, later `prime`) that share the canned-SQL pipeline.
pub(crate) fn sql_rows_local(sql: &str) -> Result<Vec<Vec<String>>, String> {
    let (ctx, _) = local_session()?;
    let (_, batches) = run_query(&ctx, sql)?;
    Ok(string_rows(&batches))
}

pub(crate) fn q(args: &QArgs, json: bool) -> Result<(), String> {
    let (ctx, _) = query_session(&args.sql)?;
    let (columns, batches) = run_typed_query(&ctx, &args.sql)?;
    note_how_it_was_read(&ctx, &args.sql);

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
/// A number is one at every width the engine has: `length()` is 32-bit,
/// `row_number()` unsigned, and a row holds them beside a 64-bit count.
fn cell_to_json(batch: &RecordBatch, col: usize, row: usize) -> serde_json::Value {
    let array = batch.column(col);
    if array.is_null(row) {
        return serde_json::Value::Null;
    }
    // One arm a width: the cell of a primitive array as a JSON number.
    macro_rules! number {
        ($width:ty) => {
            array
                .as_primitive_opt::<$width>()
                .map_or(serde_json::Value::Null, |a| a.value(row).into())
        };
    }
    match array.data_type() {
        DataType::Utf8 => array
            .as_any()
            .downcast_ref::<StringArray>()
            .map_or(serde_json::Value::Null, |a| a.value(row).into()),
        DataType::Boolean => array
            .as_any()
            .downcast_ref::<BooleanArray>()
            .map_or(serde_json::Value::Null, |a| a.value(row).into()),
        DataType::Int8 => number!(types::Int8Type),
        DataType::Int16 => number!(types::Int16Type),
        DataType::Int32 => number!(types::Int32Type),
        DataType::Int64 => number!(types::Int64Type),
        DataType::UInt8 => number!(types::UInt8Type),
        DataType::UInt16 => number!(types::UInt16Type),
        DataType::UInt32 => number!(types::UInt32Type),
        DataType::UInt64 => number!(types::UInt64Type),
        DataType::Float32 => number!(types::Float32Type),
        DataType::Float64 => number!(types::Float64Type),
        _ => array_value_to_string(array, row).unwrap_or_default().into(),
    }
}
