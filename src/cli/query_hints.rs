//! Where the thing is, when `q` refuses a name. The engine's refusal lists
//! the fields of the relation asked; it cannot say that the name wanted is
//! an edge kind, a view's column or a table of its own. One line per
//! refused name, naming tables, views and columns — the names here are the
//! ones queries were refused for, not a thesaurus.

use datafusion::error::DataFusionError;

/// Refused column names, and where what they mean lives.
const COLUMNS: &[(&[&str], &str)] = &[
    (
        &["answers"],
        "answers is an edge kind, not a column: edges WHERE kind = 'answers', src answering dst; \
         the asks view carries answer_gid and answer_status",
    ),
    (
        &["needs", "dep", "deps", "depends"],
        "needs is an edge kind, not a column: edges WHERE kind = 'needs'; \
         graph.needs_open counts a task's unmet ones",
    ),
    (
        &["closed", "closed_at", "done_at"],
        "a close time is facts.done_at; facts.terminal_at covers a drop too",
    ),
    (
        &["updated", "updated_at", "modified"],
        "the last touch is facts.last_activity",
    ),
    (
        &["labels", "label"],
        "labels is a table (gid, label, id): JOIN labels l ON l.gid = t.gid",
    ),
    (
        &["docs", "doc"],
        "doc links are not projected, so no table carries them; `show <id>` prints a task's",
    ),
    (
        &["to"],
        "the addressee is tasks.addressed_to as written; to_repo is the repo alone, \
         on tasks and on asks",
    ),
    (
        &["task_id", "task", "task_gid"],
        "the task is id (bare) and gid (repo#id) on labels, comments, log and covers",
    ),
    (
        &["at", "ts", "created_at", "timestamp"],
        "a stamp is date on comments and log, created on tasks; \
         facts carries created_at, done_at and last_activity as timestamps",
    ),
    (
        &["body"],
        "a comment's words are comments.text; body is the description, on tasks",
    ),
    (
        &["repo"],
        "repo is a column of tasks and of the views; \
         labels, comments, log, covers and edges carry gid (repo#id)",
    ),
];

/// Refused function names, and the engine's name for the same thing.
const FUNCTIONS: &[(&str, &str)] = &[(
    "group_concat",
    "group_concat is string_agg(<expr>, ', ') here",
)];

/// The line for this refusal, when the name it is about lives elsewhere.
pub(super) fn pointing_line(e: &DataFusionError) -> Option<&'static str> {
    if let Some(field) = crate::reached_for::field_not_found(e) {
        return COLUMNS
            .iter()
            .find(|(names, _)| names.contains(&field))
            .map(|(_, line)| *line);
    }
    let message = e.to_string();
    let function = message
        .split_once("Invalid function '")?
        .1
        .split('\'')
        .next()?;
    FUNCTIONS
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case(function))
        .map(|(_, line)| *line)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A hint for a name some table already has would never print: the
    /// engine resolves the name before it can be refused there. `body` and
    /// `repo` are refused on the side tables, which is what their lines say.
    #[test]
    fn hinted_names_are_not_columns_of_every_table() {
        for (names, line) in COLUMNS {
            for name in *names {
                let everywhere = crate::tables::SCHEMA
                    .iter()
                    .all(|(_, columns)| columns.contains(name));
                assert!(!everywhere, "{name} is a column of every table: {line}");
            }
        }
    }
}
