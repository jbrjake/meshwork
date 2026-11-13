//! What a close leaves behind, printed under the transition line: the live
//! tasks filed from the closed one, the live tasks that needed it and what
//! each is now, and — when it was an ask — the live tasks joined to it by
//! `relates`. Read from the store after the close is written, so the
//! closed task counts as done; nothing here is stored, and a failure to
//! read prints nothing rather than undo a close that has happened.

use super::query::{local_session, run_query, string_rows};

const LIVE: &str = "('open','doing','blocked')";
const BY_PLACE: &str = "ORDER BY coalesce(t.seq, 999999), t.created, t.id";

#[derive(Default)]
pub(super) struct Leaves {
    filed_from: Vec<Row>,
    needed_by: Vec<Dependent>,
    ask_linked: Vec<Row>,
}

struct Row {
    id: String,
    title: String,
    status: String,
}

struct Dependent {
    row: Row,
    /// Unmet needs that remain, as a listing prints them.
    waits_on: Vec<String>,
    live_children: usize,
    /// The addressee, when the dependent is itself an ask.
    to: Option<String>,
    age_days: Option<i64>,
}

impl Dependent {
    /// The queue's own predicate: open, nothing unmet, no live child, and
    /// not owed to another repo.
    fn ready(&self) -> bool {
        self.row.status == "open"
            && self.waits_on.is_empty()
            && self.live_children == 0
            && self.to.is_none()
    }

    fn state(&self) -> String {
        let mut parts = Vec::new();
        if self.row.status != "open" {
            parts.push(self.row.status.clone());
        }
        if !self.waits_on.is_empty() {
            parts.push(format!("still waits on {}", self.waits_on.join(", ")));
        }
        if parts.is_empty() && self.live_children > 0 {
            parts.push(format!("open behind {} live children", self.live_children));
        }
        if parts.is_empty() {
            if let Some(to) = &self.to {
                parts.push(format!("an ask to {to}"));
            }
        }
        if parts.is_empty() {
            parts.push("ready as of now".to_string());
            match self.age_days {
                Some(0) => parts.push("opened today".to_string()),
                Some(1) => parts.push("open 1 day".to_string()),
                Some(n) if n > 1 => parts.push(format!("open {n} days")),
                _ => {}
            }
        }
        parts.join(" — ")
    }
}

/// Read what the just-closed task leaves behind. Best-effort by design.
pub(super) fn gather(task: &crate::parse::Task) -> Leaves {
    read(task).unwrap_or_default()
}

fn read(task: &crate::parse::Task) -> Result<Leaves, String> {
    let (ctx, repo) = local_session()?;
    let rows = |sql: &str| run_query(&ctx, sql).map(|(_, batches)| string_rows(&batches));
    let local = format!("{repo}#");
    let gid = format!("{local}{}", task.id).replace('\'', "''");
    let plain = |r: &[String]| Row {
        id: r[0].clone(),
        title: r[1].clone(),
        status: r[2].clone(),
    };

    let filed_from = rows(&format!(
        "SELECT t.id, t.title, t.status FROM edges e JOIN tasks t ON t.gid = e.src_gid \
         WHERE e.kind = 'discovered-from' AND e.dst_gid = '{gid}' AND t.status IN {LIVE} \
         {BY_PLACE}"
    ))?
    .iter()
    .map(|r| plain(r))
    .collect();

    let dependents = rows(&format!(
        "SELECT t.id, t.title, t.status, t.gid, t.created, t.addressed_to \
         FROM edges e JOIN tasks t ON t.gid = e.src_gid \
         WHERE e.kind = 'needs' AND e.dst_gid = '{gid}' AND t.status IN {LIVE} {BY_PLACE}"
    ))?;
    let mut needed_by = Vec::new();
    if !dependents.is_empty() {
        // The same reading of "unmet" and "live child" the queue takes: a
        // need whose target is absent or not terminal, a child not terminal.
        let unmet = rows(
            "SELECT e.src_gid, e.dst_gid FROM edges e LEFT JOIN tasks d ON e.dst_gid = d.gid \
             WHERE e.kind = 'needs' AND (d.status IS NULL OR d.status NOT IN ('done','dropped')) \
             ORDER BY e.src_gid, e.dst_gid",
        )?;
        let children = rows(&format!(
            "SELECT c.dst_gid FROM edges c JOIN tasks ch ON c.src_gid = ch.gid \
             WHERE c.kind = 'parent' AND ch.status IN {LIVE}"
        ))?;
        let today = crate::clock::today();
        for r in &dependents {
            let dep_gid = &r[3];
            needed_by.push(Dependent {
                row: plain(r),
                waits_on: unmet
                    .iter()
                    .filter(|u| &u[0] == dep_gid)
                    .map(|u| u[1].strip_prefix(&local).unwrap_or(&u[1]).to_string())
                    .collect(),
                live_children: children.iter().filter(|c| &c[0] == dep_gid).count(),
                to: (!r[5].is_empty()).then(|| r[5].clone()),
                age_days: crate::clock::days_between(&r[4], &today),
            });
        }
    }

    // An ask is closed by its asker once the answer is done; the work that
    // cited it softly is where that answer has still to land.
    let ask_linked = if task.to.is_some() {
        rows(&format!(
            "SELECT DISTINCT t.id, t.title, t.status, coalesce(t.seq, 999999) AS place, t.created \
             FROM edges e JOIN tasks t \
               ON t.gid = CASE WHEN e.src_gid = '{gid}' THEN e.dst_gid ELSE e.src_gid END \
             WHERE e.kind = 'relates' AND (e.src_gid = '{gid}' OR e.dst_gid = '{gid}') \
               AND t.repo = '{}' AND t.status IN {LIVE} ORDER BY place, t.created, t.id",
            repo.replace('\'', "''")
        ))?
        .iter()
        .map(|r| plain(r))
        .collect()
    } else {
        Vec::new()
    };

    Ok(Leaves {
        filed_from,
        needed_by,
        ask_linked,
    })
}

impl Leaves {
    /// The text afterword: each part only when it has rows.
    pub(super) fn print(&self) {
        let row = |r: &Row, state: Option<String>| {
            let state = state
                .or_else(|| (r.status != "open").then(|| r.status.clone()))
                .map(|s| format!("  [{s}]"))
                .unwrap_or_default();
            println!(
                "{}",
                crate::cli::sanitize(&format!("  {}  {}{state}", r.id, r.title))
            );
        };
        if !self.filed_from.is_empty() {
            println!("filed from it, still open ({}):", self.filed_from.len());
            self.filed_from.iter().for_each(|r| row(r, None));
        }
        if !self.needed_by.is_empty() {
            println!("needed it ({}):", self.needed_by.len());
            self.needed_by
                .iter()
                .for_each(|d| row(&d.row, Some(d.state())));
        }
        if !self.ask_linked.is_empty() {
            println!(
                "linked to this ask, yet to take its answer in ({}):",
                self.ask_linked.len()
            );
            self.ask_linked.iter().for_each(|r| row(r, None));
        }
    }

    /// The same three lists for `--json`, present and empty when there is
    /// nothing.
    pub(super) fn json(&self) -> serde_json::Value {
        let plain =
            |r: &Row| serde_json::json!({ "id": r.id, "title": r.title, "status": r.status });
        serde_json::json!({
            "filed_from": self.filed_from.iter().map(plain).collect::<Vec<_>>(),
            "needed_by": self.needed_by.iter().map(|d| serde_json::json!({
                "id": d.row.id, "title": d.row.title, "status": d.row.status,
                "ready": d.ready(), "age_days": d.age_days, "waits_on": d.waits_on,
            })).collect::<Vec<_>>(),
            "ask_linked": self.ask_linked.iter().map(plain).collect::<Vec<_>>(),
        })
    }
}
