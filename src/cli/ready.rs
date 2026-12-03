//! `ready`: the queue. The rows are the normative SQL's (`query::READY_SQL`,
//! DESIGN §5); a stated focus narrows them (`scope.rs`); beneath them, this
//! repo's asks out and the asks addressed to it. Listings cap at 20 with an
//! explicit marker (MW-D2).

use super::query::{answer_json, local_session_store, run_query, string_rows};
use super::query::{LISTING_CAP, READY_SQL};

#[derive(clap::Args)]
pub(crate) struct ReadyArgs {
    /// Show every ready task instead of the first 20.
    #[arg(long)]
    all: bool,
    #[command(flatten)]
    scope: super::scope::ScopeArgs,
}

/// Incoming and outgoing asks stay a footnote each, never a second
/// worklist (MW-D2 spirit).
const ADDRESSED_CAP: usize = 5;

pub(crate) fn run(args: &ReadyArgs, json: bool) -> Result<(), String> {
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
    // A stated focus drops rows from the ready set; the set and its order
    // are the SQL's either way.
    let whole = string_rows(&batches);
    let ready_n = whole.len();
    let tasks = super::scope::valid_tasks(&store);
    let scope = super::scope::Scope::resolve(&args.scope, &tasks, &repo, union.as_deref())?;
    let rows = match &scope {
        Some(scope) => scope.narrow(&whole, &tasks),
        None => whole,
    };
    let total = rows.len();
    let cap = if args.all {
        total
    } else {
        LISTING_CAP.min(total)
    };

    let ages = Ages::read(&store);
    if json {
        let scope = super::scope::json(scope.as_ref(), total, ready_n);
        let mut data = ready_json(
            &rows[..cap],
            total,
            &scope,
            &inbox,
            &asks_out,
            &today,
            &ages,
        );
        // Whether a session takes another task off this queue is the
        // store's to say: the plugin's boundary hook reads the line here,
        // null when the config names none, and whether a line was written
        // where nothing reads it, which is not the same as naming none.
        data["session"] = serde_json::json!({
            crate::store::HANDOFF_ABOVE_TOKENS: store.config.handoff_above_tokens(),
            "handoff_line_misplaced": store.config.handoff_line_misplaced(),
        });
        crate::cli::emit_json("ready", &data);
    } else {
        if let Some(scope) = &scope {
            println!("{}", crate::cli::sanitize(&scope.line(total, ready_n)));
        }
        print_ready_rows(&rows[..cap], &ages);
        if total > cap {
            println!("… and {} more (use --all)", total - cap);
        }
        if total == 0 {
            let scoped = if scope.is_some() {
                " in this scope"
            } else {
                ""
            };
            println!("nothing ready{scoped}");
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

/// When each task last became ready, and the clock to age it by — read
/// from the store's own files (`ready_since`): this session never
/// registers the views that carry the column.
struct Ages {
    since: std::collections::BTreeMap<String, crate::ready_since::Moment>,
    now: Option<i64>,
}

impl Ages {
    fn read(store: &crate::store::RepoStore) -> Self {
        Self {
            since: crate::ready_since::of_store(store),
            now: crate::views::stamp_secs(&crate::clock::stamp()),
        }
    }

    /// The stamp `id` has been ready since, and the whole days since then.
    fn of(&self, id: &str) -> Option<(&str, i64)> {
        let since = self.since.get(id)?;
        let days = (self.now? - since.secs).max(0) / 86_400;
        Some((&since.stamp, days))
    }
}

/// One line per ready task: id, title, what is odd about it, and from one
/// day up how long it has been ready.
fn print_ready_rows(rows: &[Vec<String>], ages: &Ages) {
    for row in rows {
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
        let age = match ages.of(&row[0]) {
            Some((_, days)) if days >= 1 => format!("  (ready {days}d)"),
            _ => String::new(),
        };
        println!(
            "{}  {}{}{gap}{age}",
            row[0],
            crate::cli::sanitize(&row[1]),
            crate::cli::sanitize(&claim)
        );
    }
}

/// The `ready --json` payload: the capped rows, the true total, the scope
/// they were narrowed to, the inbox and this repo's asks out, each ask
/// with its answer's state.
fn ready_json(
    rows: &[Vec<String>],
    total: usize,
    scope: &serde_json::Value,
    inbox: &[crate::addressed::Ask],
    asks_out: &[crate::addressed::Outbound],
    today: &str,
    ages: &Ages,
) -> serde_json::Value {
    let shown: Vec<_> = rows
        .iter()
        .map(|r| {
            let age = ages.of(&r[0]);
            serde_json::json!({ "id": r[0], "title": r[1],
                "claimed_by": (!r[2].is_empty()).then(|| r[2].clone()),
                "needs_verify": r[3].is_empty(),
                "ready_since": age.map(|(stamp, _)| stamp),
                "ready_days": age.map(|(_, days)| days) })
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
    serde_json::json!({ "total": total, "rows": shown, "scope": scope,
        "addressed": addressed, "asks_out": out })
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
