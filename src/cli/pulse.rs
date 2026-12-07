//! The pulse block of `prime` (MW-S6): the repo's `pulse` row as up to
//! five weather lines — flow, queue, graph, asks, friction — every count
//! with its denominator, a line whose every count is zero omitted, each
//! line byte-clamped. The numbers are `pulse::compute`'s, equal to the
//! view by the differential test; this file only renders them. Also the
//! budget dance: when the digest would overflow, also-ready shrinks to a
//! floor, then the friction line goes, then the graph line — each cut
//! loud — before the digest's truncation tail is the last resort.

use crate::pulse::{Pulse, TRIAGE_GROUPS};
use crate::write::clamp_bytes;
use std::fmt::Write as _;

/// Per-line clamp, the digest's.
const LINE_CLAMP: usize = 160;
/// Also-ready rows the budget dance keeps at minimum.
pub(crate) const ALSO_READY_FLOOR: usize = 3;
/// Rows of other sessions' `doing` tasks the dance keeps at minimum.
const DOING_ELSEWHERE_FLOOR: usize = 3;
/// Rows of `doing` and `blocked` tasks the weather keeps at minimum.
const WEATHER_ROWS_FLOOR: usize = 6;
/// What a cut line says instead of its numbers.
const CUT: &str = "cut (6KB budget)";

/// What the budget dance has given up so far.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Cuts {
    /// Rows shown of the weather's `doing` and `blocked` tasks.
    pub weather_rows: usize,
    /// Rows shown of the tasks other sessions left in `doing`.
    pub doing_elsewhere: usize,
    /// The inbox collapsed to its count, oldest age and the listing verb.
    pub inbox: bool,
    /// Also-ready rows shown.
    pub also_ready: usize,
    /// The friction line replaced by its cut marker.
    pub friction: bool,
    /// The graph line replaced by its cut marker.
    pub graph: bool,
}

fn any_nonzero(counts: &[i64]) -> bool {
    counts.iter().any(|c| *c != 0)
}

fn days(d: f64) -> String {
    format!("{d:.1}d")
}

fn flow(p: &Pulse, window_days: i64) -> Option<String> {
    any_nonzero(&[p.filed_w, p.filed_from_w, p.done_w, p.dropped_w]).then(|| {
        let live = p.open_n + p.doing_n + p.blocked_n;
        format!(
            "- flow {window_days}d: filed {} ({} from other tasks) \u{b7} done {} \u{b7} dropped {} \
             \u{b7} backlog {live} ({:+})",
            p.filed_w, p.filed_from_w, p.done_w, p.dropped_w, p.backlog_delta_w
        )
    })
}

fn queue(p: &Pulse) -> Option<String> {
    any_nonzero(&[
        p.open_n,
        p.doing_n,
        p.blocked_n,
        p.ready_n,
        p.doing_stale,
        p.past_triage,
    ])
    .then(|| {
        let mut s = format!(
            "- queue: ready {} of {} open \u{b7} doing {} ({} stale) \u{b7} blocked {}",
            p.ready_n, p.open_n, p.doing_n, p.doing_stale, p.blocked_n
        );
        if let Some(d) = p.open_age_med_d {
            let _ = write!(s, " \u{b7} open age med {}", days(d));
        }
        let _ = write!(s, " \u{b7} {} past 14d", p.past_triage);
        let named: Vec<String> = p
            .past_triage_groups
            .iter()
            .take(TRIAGE_GROUPS)
            .map(|(g, n)| format!("{g} {n}"))
            .collect();
        if !named.is_empty() {
            let _ = write!(s, ": {}", named.join(" \u{b7} "));
            if p.past_triage_groups.len() > TRIAGE_GROUPS {
                let _ = write!(s, " \u{b7} +{}", p.past_triage_groups.len() - TRIAGE_GROUPS);
            }
        }
        s
    })
}

fn graph(p: &Pulse) -> Option<String> {
    any_nonzero(&[
        p.lanes_multi,
        p.unlockers,
        p.needs_behind_n,
        p.blocked_foreign,
        p.blocked_unresolved,
        p.owed_foreign,
    ])
    .then(|| {
        let mut s = format!("- graph: {} lanes", p.lanes_multi);
        if let Some((id, n)) = &p.top_unlocker {
            let _ = write!(s, " \u{b7} unlocks most {id} ({n})");
        }
        let _ = write!(
            s,
            " \u{b7} needs-behind {} \u{b7} blocked on foreign {} \u{b7} unresolved {} \u{b7} owed to others {}",
            p.needs_behind_n, p.blocked_foreign, p.blocked_unresolved, p.owed_foreign
        );
        s
    })
}

fn asks(p: &Pulse) -> Option<String> {
    let half = |label: &str, n: i64, oldest: Option<f64>| {
        (n > 0).then(|| {
            let age = oldest.map_or(String::new(), |d| format!(" (oldest {})", days(d)));
            format!("{label} {n}{age}")
        })
    };
    let parts: Vec<String> = [
        half("owed by me", p.asks_in_open, p.asks_in_oldest_d),
        half("owed to me", p.asks_out_open, p.asks_out_oldest_d),
    ]
    .into_iter()
    .flatten()
    .collect();
    (!parts.is_empty()).then(|| format!("- asks: {}", parts.join(" \u{b7} ")))
}

fn friction(p: &Pulse, window_days: i64) -> Option<String> {
    any_nonzero(&[
        p.close_attempts_w,
        p.reopens_w,
        p.blocks_w,
        p.thrash_n,
        p.handoff_stale_n,
    ])
    .then(|| {
        let thrash = p
            .top_thrash
            .as_ref()
            .map_or(String::new(), |(id, n)| format!(" ({id}: {n} actors)"));
        format!(
            "- friction {window_days}d: close attempts {} \u{b7} reopens {} \u{b7} blocks {} \
             \u{b7} thrash {}{thrash} \u{b7} handoffs citing closed tasks {}",
            p.close_attempts_w, p.reopens_w, p.blocks_w, p.thrash_n, p.handoff_stale_n
        )
    })
}

/// Repos the upstream line names before it counts the rest.
const UPSTREAM_REPOS: usize = 3;

/// `- upstream since <stamp>: closed N with no edge here · <repo> n · …`
/// (MW-S18): one look's count, by closing repo, the window named by where
/// it starts — the bookmark's stamp, or the stats window when no bookmark
/// could be used. No look, or nothing closed, is no line. It reports a
/// count and names no list.
pub(crate) fn upstream_line(
    look: Option<&crate::upstream::Look>,
    window_days: i64,
) -> Option<String> {
    let look = look.filter(|l| l.closed > 0)?;
    let window = if look.bookmarked {
        format!("since {}", crate::clock::stamp_of(look.since))
    } else {
        format!("{window_days}d")
    };
    let mut s = format!(
        "- upstream {window}: closed {} with no edge here",
        look.closed
    );
    for (repo, n) in look.repos.iter().take(UPSTREAM_REPOS) {
        let _ = write!(s, " \u{b7} {repo} {n}");
    }
    if look.repos.len() > UPSTREAM_REPOS {
        let _ = write!(s, " \u{b7} +{}", look.repos.len() - UPSTREAM_REPOS);
    }
    Some(clamp_bytes(&s, LINE_CLAMP))
}

/// The look as JSON; null when there was no union to look at.
pub(crate) fn upstream_json(look: Option<&crate::upstream::Look>) -> serde_json::Value {
    look.map_or(serde_json::Value::Null, |l| {
        serde_json::json!({
            "since": crate::clock::stamp_of(l.since), "bookmarked": l.bookmarked,
            "closed": l.closed,
            "repos": l.repos.iter()
                .map(|(repo, n)| serde_json::json!({ "repo": repo, "closed": n }))
                .collect::<Vec<_>>(),
        })
    })
}

/// The block, in order, clamped; a cut line keeps its label and says so.
pub(crate) fn lines(p: &Pulse, window_days: i64, cuts: &Cuts) -> Vec<String> {
    let cut = |line: Option<String>, label: &str, cut: bool| {
        line.map(|l| if cut { format!("- {label}: {CUT}") } else { l })
    };
    [
        flow(p, window_days),
        queue(p),
        cut(graph(p), "graph", cuts.graph),
        asks(p),
        cut(friction(p, window_days), "friction", cuts.friction),
    ]
    .into_iter()
    .flatten()
    .map(|l| clamp_bytes(&l, LINE_CLAMP))
    .collect()
}

/// `cites N closed tasks (ids…) — handoff may be stale`, for the next block.
pub(crate) fn cites_line(cited: &[String], repo: &str) -> Option<String> {
    if cited.is_empty() {
        return None;
    }
    let prefix = format!("{repo}#");
    let mut named: Vec<&str> = cited
        .iter()
        .take(3)
        .map(|g| g.strip_prefix(&prefix).unwrap_or(g))
        .collect();
    let more = cited.len().saturating_sub(3);
    let extra;
    if more > 0 {
        extra = format!("+{more}");
        named.push(&extra);
    }
    let noun = if cited.len() == 1 { "task" } else { "tasks" };
    Some(clamp_bytes(
        &format!(
            "  cites {} closed {noun} ({}) \u{2014} handoff may be stale",
            cited.len(),
            named.join(", ")
        ),
        LINE_CLAMP,
    ))
}

/// The row as JSON, the view's column names, plus the ids the lines name.
pub(crate) fn json(p: &Pulse) -> serde_json::Value {
    let pair = |v: &Option<(String, i64)>, key: &str| {
        v.as_ref()
            .map(|(id, n)| serde_json::json!({ "id": id, key: n }))
    };
    serde_json::json!({
        "open_n": p.open_n, "doing_n": p.doing_n, "blocked_n": p.blocked_n,
        "done_n": p.done_n, "dropped_n": p.dropped_n,
        "filed_w": p.filed_w, "filed_from_w": p.filed_from_w, "done_w": p.done_w,
        "dropped_w": p.dropped_w, "started_w": p.started_w, "backlog_delta_w": p.backlog_delta_w,
        "doing_stale": p.doing_stale, "open_age_med_d": p.open_age_med_d, "past_triage": p.past_triage,
        "past_triage_groups": p.past_triage_groups.iter()
            .map(|(g, n)| serde_json::json!({ "group": g, "n": n })).collect::<Vec<_>>(),
        "ready_n": p.ready_n, "unlockers": p.unlockers, "lanes_multi": p.lanes_multi,
        "needs_behind_n": p.needs_behind_n, "blocked_foreign": p.blocked_foreign,
        "blocked_unresolved": p.blocked_unresolved, "owed_foreign": p.owed_foreign,
        "top_unlocker": pair(&p.top_unlocker, "unlock"),
        "asks_in_open": p.asks_in_open, "asks_in_oldest_d": p.asks_in_oldest_d,
        "asks_out_open": p.asks_out_open, "asks_out_oldest_d": p.asks_out_oldest_d,
        "close_attempts_w": p.close_attempts_w, "reopens_w": p.reopens_w, "blocks_w": p.blocks_w,
        "thrash_n": p.thrash_n, "top_thrash": pair(&p.top_thrash, "actors"),
        "handoff_stale_n": p.handoff_stale_n,
    })
}

/// The weather under the given cuts. Uncut, every line of it. Cut, the
/// rows of `doing` and `blocked` tasks stop at the floor and one line in
/// their place counts the rest and names where they are; every other
/// line of the weather stands.
pub(crate) fn weather_under(weather: &[String], cuts: &Cuts) -> Vec<String> {
    let is_row = |l: &String| l.starts_with("- doing ") || l.starts_with("- blocked ");
    let rows = weather.iter().filter(|l| is_row(l)).count();
    let shown = cuts.weather_rows;
    if rows <= shown {
        return weather.to_vec();
    }
    let mut out = Vec::new();
    let mut seen = 0;
    for line in weather {
        if is_row(line) {
            seen += 1;
            if seen == shown + 1 {
                out.push(format!(
                    "- \u{2026} {} more doing or blocked (6KB budget) \u{2014} `blocked` lists the blocked",
                    rows - shown
                ));
            }
            if seen > shown {
                continue;
            }
        }
        out.push(line.clone());
    }
    out
}

fn size(lines: &[String]) -> usize {
    lines.iter().map(|l| l.len() + 1).sum()
}

/// Build the digest under `budget` bytes, starting from `uncut` and
/// giving up the least first: the rows of other sessions' `doing` tasks
/// down to the floor — the weather lists them too; the
/// inbox list collapses to a pointer that still carries its count, age
/// and verb; then also-ready down to the floor, then friction, then
/// graph; and last the weather's own rows of `doing` and `blocked` tasks
/// down to the floor — the one part of the digest with no cap of its
/// own, so the one that filled the budget above the questions held for
/// the director and left them to the caller's truncation tail, which
/// takes whatever still overflows after that.
pub(crate) fn fit(budget: usize, uncut: Cuts, build: impl Fn(&Cuts) -> Vec<String>) -> Vec<String> {
    let mut cuts = uncut;
    let steps: [fn(&mut Cuts); 6] = [
        |c| c.doing_elsewhere = c.doing_elsewhere.min(DOING_ELSEWHERE_FLOOR),
        |c| c.inbox = true,
        |c| c.also_ready = c.also_ready.min(ALSO_READY_FLOOR),
        |c| c.friction = true,
        |c| c.graph = true,
        |c| c.weather_rows = c.weather_rows.min(WEATHER_ROWS_FLOOR),
    ];
    let mut lines = build(&cuts);
    for step in steps {
        if size(&lines) <= budget {
            break;
        }
        step(&mut cuts);
        lines = build(&cuts);
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One six-byte line for each thing a cut can take away.
    fn build(c: &Cuts) -> Vec<String> {
        let mut lines = vec!["wrows"; c.weather_rows];
        lines.extend(vec!["doing"; c.doing_elsewhere]);
        lines.extend(vec!["ready"; c.also_ready]);
        lines.extend((!c.inbox).then_some("inbox"));
        lines.extend((!c.friction).then_some("frict"));
        lines.extend((!c.graph).then_some("graph"));
        lines.into_iter().map(String::from).collect()
    }

    /// How many of each line a digest fitted to `budget` keeps:
    /// weather rows, doing, inbox, ready, friction, graph.
    fn kept(budget: usize) -> [usize; 6] {
        let uncut = Cuts {
            weather_rows: 8,
            doing_elsewhere: 5,
            also_ready: 9,
            ..Cuts::default()
        };
        let lines = fit(budget, uncut, build);
        ["wrows", "doing", "inbox", "ready", "frict", "graph"]
            .map(|w| lines.iter().filter(|l| *l == w).count())
    }

    /// Both directions on one line, in the order `asks` lists them: the
    /// asks addressed to this repo first, then its own.
    #[test]
    fn stats_asks_line_names_in_as_owed_by_me_and_out_as_owed_to_me() {
        let p = Pulse {
            asks_in_open: 3,
            asks_in_oldest_d: Some(58.1),
            asks_out_open: 1,
            asks_out_oldest_d: Some(63.3),
            ..Pulse::default()
        };
        assert_eq!(
            asks(&p).as_deref(),
            Some("- asks: owed by me 3 (oldest 58.1d) \u{b7} owed to me 1 (oldest 63.3d)")
        );
    }

    #[test]
    fn fit_gives_up_the_least_first() {
        // 8 + 5 + 1 + 9 + 1 + 1 lines of six bytes: 150 whole.
        assert_eq!(kept(150), [8, 5, 1, 9, 1, 1], "everything fits");
        assert_eq!(kept(149), [8, 3, 1, 9, 1, 1], "other sessions' rows first");
        assert_eq!(kept(137), [8, 3, 0, 9, 1, 1], "then the inbox");
        assert_eq!(kept(131), [8, 3, 0, 3, 1, 1], "then also-ready");
        assert_eq!(kept(95), [8, 3, 0, 3, 0, 1], "then friction");
        assert_eq!(kept(89), [8, 3, 0, 3, 0, 0], "then graph");
        assert_eq!(kept(83), [6, 3, 0, 3, 0, 0], "then the weather's rows");
        assert_eq!(kept(0), [6, 3, 0, 3, 0, 0], "the rest is the caller's tail");
    }
}
