//! Where the thing is, when `q` refuses a name. The engine's refusal lists
//! the fields of the relation asked; it cannot say that the name wanted is
//! an edge kind, a view's column or a table of its own. One line per
//! refused name, naming tables, views and columns — the names here are the
//! ones queries were refused for, not a thesaurus.
//!
//! One refusal is not about a name the engine missed. A subquery that names
//! a column its own relation lacks is planned without complaint: SQL reads
//! the name from the query around the subquery. When the engine then cannot
//! run what that made, its message is a dump of the expression, so the
//! refusal is rebuilt here from the plan: the name, the relation it is no
//! column of, where it was read from, and the columns that relation has.
//!
//! And one refused name is in the query's own text: a recursive CTE's
//! column list has it, and the CTE's recursive arm does not.

use std::borrow::Cow;
use std::ops::ControlFlow;

use datafusion::common::tree_node::{TreeNode, TreeNodeRecursion};
use datafusion::common::{Column, TableReference};
use datafusion::error::DataFusionError;
use datafusion::logical_expr::{Expr, LogicalPlan, Subquery};
use datafusion::prelude::SessionContext;
use datafusion::sql::sqlparser::ast::{Ident, Query, TableFactor, Visit, Visitor};
use datafusion::sql::sqlparser::dialect::GenericDialect;
use datafusion::sql::sqlparser::parser::Parser;

/// How the engine's refusal of an expression it cannot run reads.
const UNSUPPORTED: &str = "does not support logical expression";

/// The words only the refusal built by [`outer_read`] carries.
const OUTER_READ: &str = "from the query around it";

/// The refusal for a subquery the engine could not run because a name in it
/// is no column of a relation it is over. Any other error comes back as it
/// was, and so does this one when the plan shows no such name.
pub(super) async fn outer_read(
    ctx: &SessionContext,
    sql: &str,
    e: DataFusionError,
) -> DataFusionError {
    if !e.to_string().contains(UNSUPPORTED) {
        return e;
    }
    let Ok(frame) = super::query::read_only(ctx, sql).await else {
        return e;
    };
    misread_name(frame.logical_plan()).map_or(e, DataFusionError::Plan)
}

/// Whether a refusal is the one [`outer_read`] builds.
pub(super) fn is_outer_read(e: &DataFusionError) -> bool {
    matches!(e, DataFusionError::Plan(message) if message.contains(OUTER_READ))
}

/// The refusal's text for the first subquery of the plan, nested ones
/// included, that reads from outside itself a name none of its own relations
/// has.
fn misread_name(plan: &LogicalPlan) -> Option<String> {
    let mut found = None;
    let _ = plan.apply_with_subqueries(|node| {
        node.apply_expressions(|top| {
            top.apply(|e| {
                let subquery = match e {
                    Expr::InSubquery(within) => &within.subquery,
                    Expr::Exists(exists) => &exists.subquery,
                    Expr::ScalarSubquery(scalar) => scalar,
                    _ => return Ok(TreeNodeRecursion::Continue),
                };
                found = misread_in(subquery);
                Ok(if found.is_some() {
                    TreeNodeRecursion::Stop
                } else {
                    TreeNodeRecursion::Continue
                })
            })
        })
    });
    found
}

/// Two lines for one subquery: what it read and from where, then what its
/// relations have. None when every outer column it reads shares its name
/// with a column of one of them — a subquery tied to the outer query on
/// purpose compares the two.
fn misread_in(subquery: &Subquery) -> Option<String> {
    let mut relations: Vec<(String, Vec<String>)> = Vec::new();
    let _ = subquery.subquery.apply(|node| {
        if let LogicalPlan::TableScan(scan) = node {
            let name = scan.table_name.table().to_string();
            if !relations.iter().any(|(known, _)| *known == name) {
                let columns = scan.source.schema();
                let columns = columns.fields().iter().map(|f| f.name().clone()).collect();
                relations.push((name, columns));
            }
        }
        Ok(TreeNodeRecursion::Continue)
    });
    if relations.is_empty() {
        return None;
    }
    let read = subquery.outer_ref_columns.iter().find_map(|e| match e {
        Expr::OuterReferenceColumn(_, column)
            if !relations
                .iter()
                .any(|(_, columns)| columns.contains(&column.name)) =>
        {
            Some(column)
        }
        _ => None,
    })?;
    let names: Vec<&str> = relations.iter().map(|(name, _)| name.as_str()).collect();
    let has: Vec<String> = relations
        .iter()
        .map(|(name, columns)| format!("{name} has {}", columns.join(", ")))
        .collect();
    Some(format!(
        "{} is not a column of {}, so the subquery read {} {OUTER_READ}, which the engine \
         cannot run\n  {}: name one of them, or qualify the column meant",
        read.name,
        names.join(" or "),
        read.flat_name(),
        has.join("; "),
    ))
}

/// What only a regex gives meaning to. A pattern with an `_` and none of
/// these was written for `LIKE`.
const REGEX_SYNTAX: &[char] = &[
    '.', '*', '+', '?', '(', ')', '[', ']', '{', '}', '|', '\\', '^', '$',
];

/// Whether a `SIMILAR TO` pattern was written with the standard's
/// wildcards: a `%`, which no regex uses, or an `_` in a pattern that has
/// nothing of a regex in it. An `_` beside regex syntax is a character the
/// author meant.
fn standard_wildcards(pattern: &str) -> bool {
    pattern.contains('%') || (pattern.contains('_') && !pattern.contains(REGEX_SYNTAX))
}

/// One line for each `SIMILAR TO` pattern of the query, subqueries
/// included, that carries the standard's wildcards. The engine runs the
/// operator as a regex matched anywhere in the text, so `%` and `_` are
/// characters there and such a pattern finds nothing, without a word. The
/// query has run and its rows stand; the line says how they were read. A
/// pattern that is not a string in the query's own text is left alone.
pub(super) async fn similar_to_notes(ctx: &SessionContext, sql: &str) -> Vec<String> {
    let Ok(plan) = ctx.state().create_logical_plan(sql).await else {
        return Vec::new();
    };
    let mut patterns: Vec<String> = Vec::new();
    let _ = plan.apply_with_subqueries(|node| {
        node.apply_expressions(|top| {
            top.apply(|e| {
                if let Expr::SimilarTo(like) = e {
                    if let Expr::Literal(value, _) = like.pattern.as_ref() {
                        if let Some(Some(pattern)) = value.try_as_str() {
                            if standard_wildcards(pattern) && !patterns.iter().any(|p| p == pattern)
                            {
                                patterns.push(pattern.to_string());
                            }
                        }
                    }
                }
                Ok(TreeNodeRecursion::Continue)
            })
        })
    });
    patterns
        .iter()
        .map(|pattern| {
            format!(
                "SIMILAR TO '{pattern}' was read as a regex, matched anywhere in the text: % and \
                 _ are characters there, never wildcards — write LIKE '{pattern}' for the \
                 wildcards, or ~ '<regex>'"
            )
        })
        .collect()
}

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
        "repo is a column of tasks and of every view but clock, asks (from_repo, to_repo) \
         and mentions (src_repo); labels, comments, log, covers and edges carry gid (repo#id)",
    ),
];

/// Refused function names, and the engine's name for the same thing.
const FUNCTIONS: &[(&str, &str)] = &[(
    "group_concat",
    "group_concat is string_agg(<expr>, ', ') here",
)];

/// A recursive CTE declared with a column list: its name, the names its
/// own body reads it under (the name, and each alias the body gives it),
/// and the list.
struct ListedCte {
    name: String,
    read_as: Vec<String>,
    list: Vec<String>,
}

/// A name as the engine holds it: lowercased unless it was quoted.
fn held(ident: &Ident) -> String {
    if ident.quote_style.is_some() {
        ident.value.clone()
    } else {
        ident.value.to_ascii_lowercase()
    }
}

/// Every listed recursive CTE of a statement, nested queries included.
struct ListedCtes(Vec<ListedCte>);

impl Visitor for ListedCtes {
    type Break = ();

    fn pre_visit_query(&mut self, query: &Query) -> ControlFlow<()> {
        let recursive = query.with.as_ref().filter(|with| with.recursive);
        for cte in recursive.iter().flat_map(|with| &with.cte_tables) {
            if cte.alias.columns.is_empty() {
                continue;
            }
            let name = held(&cte.alias.name);
            let mut body = ReadAs {
                cte: &name,
                names: vec![name.clone()],
            };
            let _ = cte.query.visit(&mut body);
            self.0.push(ListedCte {
                read_as: body.names,
                list: cte.alias.columns.iter().map(|c| held(&c.name)).collect(),
                name,
            });
        }
        ControlFlow::Continue(())
    }
}

/// The names one CTE is read under inside its own body.
struct ReadAs<'a> {
    cte: &'a str,
    names: Vec<String>,
}

impl Visitor for ReadAs<'_> {
    type Break = ();

    fn pre_visit_table_factor(&mut self, factor: &TableFactor) -> ControlFlow<()> {
        if let TableFactor::Table {
            name,
            alias: Some(alias),
            ..
        } = factor
        {
            let of_cte = matches!(name.0.as_slice(), [part]
                if part.as_ident().is_some_and(|ident| held(ident) == self.cte));
            if of_cte {
                self.names.push(held(&alias.name));
            }
        }
        ControlFlow::Continue(())
    }
}

/// The relation a column was written under or found in.
fn relation(column: &Column) -> Option<&str> {
    column.relation.as_ref().map(TableReference::table)
}

/// The line for a name refused inside a recursive CTE's own recursive arm
/// because only the CTE's column list has it. The engine applies the list
/// to the CTE as the query after it reads it; the arm that reads the CTE
/// back is planned against the first arm, whose names it keeps. The columns
/// the refusal found in scope there are the first arm's, in order, so the
/// listed name's place in the list is its place among them.
fn listed_name_line(e: &DataFusionError, sql: &str) -> Option<String> {
    let (refused, in_scope) = crate::reached_for::not_found(e)?;
    let statements = Parser::parse_sql(&GenericDialect {}, sql).ok()?;
    let mut ctes = ListedCtes(Vec::new());
    let _ = statements.visit(&mut ctes);
    ctes.0.iter().find_map(|cte| {
        let place = cte.list.iter().position(|name| *name == refused.name)?;
        let known = |name: &&str| cte.read_as.iter().any(|read| read == name);
        let read_as = match relation(refused) {
            Some(written) => Some(written).filter(known)?,
            None => in_scope.iter().filter_map(relation).find(known)?,
        };
        let inside = in_scope
            .iter()
            .filter(|column| relation(column) == Some(read_as))
            .nth(place)?;
        Some(format!(
            "{cte}({list}) names the columns for the query after the CTE; inside its \
             recursive arm they keep the first arm's names, so {listed} is {inside} there — \
             or write <expr> AS {listed} in the first arm",
            cte = cte.name,
            list = cte.list.join(", "),
            listed = refused.name,
            inside = inside.quoted_flat_name(),
        ))
    })
}

/// The line for this refusal, when the name it is about lives elsewhere.
pub(super) fn pointing_line(e: &DataFusionError, sql: &str) -> Option<Cow<'static, str>> {
    if let Some(line) = listed_name_line(e, sql) {
        return Some(Cow::Owned(line));
    }
    if let Some(field) = crate::reached_for::field_not_found(e) {
        return COLUMNS
            .iter()
            .find(|(names, _)| names.contains(&field))
            .map(|(_, line)| Cow::Borrowed(*line));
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
        .map(|(_, line)| Cow::Borrowed(*line))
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
