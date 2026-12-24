//! The names a query reaches for that the projection does not carry
//! (FORMAT.md §Projection, *Reached-for names*): the flag's spelling of a
//! column, the bare id where `edges` carries a gid. They are never columns
//! of the seven tables — `SELECT *` does not return them, and a query the
//! projection can plan never sees them — so a session puts them in scope
//! only after the projection has refused a query for one. They are short
//! words a query also uses as its own aliases; as columns they could change
//! what a working `GROUP BY src` means, and resolved this way they cannot.

use datafusion::common::{Column, SchemaError};
use datafusion::error::{DataFusionError, Result as DfResult};
use datafusion::prelude::SessionContext;

/// One reached-for name: the tables that answer to it, and what it reads
/// as — SQL over the table's own columns, the definition FORMAT.md gives.
pub struct Name {
    /// The tables that answer to it.
    pub tables: &'static [&'static str],
    /// The name as a query writes it.
    pub name: &'static str,
    /// What it reads as, over the table's own columns.
    pub sql: &'static str,
    /// One clause for `q --help`.
    pub reads: &'static str,
}

/// Every reached-for name, in the order `q --help` lists them.
pub const NAMES: [Name; 4] = [
    Name {
        tables: &["tasks"],
        name: "cat",
        sql: "category",
        reads: "category",
    },
    Name {
        tables: &["tasks"],
        name: "to_repo",
        sql: "split_part(addressed_to, '#', 1)",
        reads: "the repo addressed_to names, as asks.to_repo",
    },
    Name {
        tables: &["edges"],
        name: "src",
        sql: "split_part(src_gid, '#', 2)",
        reads: "the declaring task's id",
    },
    Name {
        tables: &["edges"],
        name: "dst",
        sql: "CASE WHEN split_part(dst_gid, '#', 1) = split_part(src_gid, '#', 1) \
              THEN split_part(dst_gid, '#', 2) ELSE dst_gid END",
        reads: "the target's id; repo#id when it is another repo's task",
    },
];

/// The column a planning error could not find and the columns that were in
/// scope where it looked, whatever wraps the error.
#[must_use]
pub fn not_found(e: &DataFusionError) -> Option<(&Column, &[Column])> {
    let DataFusionError::SchemaError(schema, _) = e.find_root() else {
        return None;
    };
    let SchemaError::FieldNotFound {
        field,
        valid_fields,
    } = schema.as_ref()
    else {
        return None;
    };
    Some((field, valid_fields))
}

/// The field a planning error could not find, whatever wraps the error.
#[must_use]
pub fn field_not_found(e: &DataFusionError) -> Option<&str> {
    not_found(e).map(|(field, _)| field.name.as_str())
}

/// The projection refused the query for a reached-for name.
#[must_use]
pub fn refused_for_one(e: &DataFusionError) -> bool {
    field_not_found(e).is_some_and(|field| NAMES.iter().any(|n| n.name == field))
}

/// The error is an unknown name — with the names in scope, one that no
/// table answers to under any spelling.
#[must_use]
pub fn still_unknown(e: &DataFusionError) -> bool {
    field_not_found(e).is_some()
}

/// Put the names in scope: every table that answers to one is registered
/// again as itself plus them. A view registered before this keeps reading
/// the projection — its plan holds the tables it was planned against.
///
/// # Errors
/// Only a definition in [`NAMES`] that does not plan — a bug, not data.
pub async fn register(ctx: &SessionContext) -> DfResult<()> {
    let mut tables: Vec<&str> = Vec::new();
    for table in NAMES.iter().flat_map(|n| n.tables) {
        if !tables.contains(table) {
            tables.push(table);
        }
    }
    for table in tables {
        let mut df = ctx.table(table).await?;
        for n in NAMES.iter().filter(|n| n.tables.contains(&table)) {
            let expr = df.parse_sql_expr(n.sql)?;
            df = df.with_column(n.name, expr)?;
        }
        ctx.deregister_table(table)?;
        ctx.register_table(table, df.into_view())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every definition plans against the registered tables, names a
    /// column no table already has, and lands last in its table.
    #[test]
    fn every_name_plans_and_shadows_nothing() {
        for n in &NAMES {
            for table in n.tables {
                let (_, columns) = crate::tables::SCHEMA
                    .iter()
                    .find(|(t, _)| t == table)
                    .unwrap_or_else(|| panic!("{table} is not a table"));
                assert!(!columns.contains(&n.name), "{table}.{} exists", n.name);
            }
        }
        let rt = tokio::runtime::Runtime::new().unwrap();
        let ctx = crate::tables::session_for(&[], &[]).unwrap();
        rt.block_on(register(&ctx)).unwrap();
        for n in &NAMES {
            for table in n.tables {
                let df = rt.block_on(ctx.table(*table)).unwrap();
                let names: Vec<&str> = df
                    .schema()
                    .fields()
                    .iter()
                    .map(|f| f.name().as_str())
                    .collect();
                let (_, columns) = crate::tables::SCHEMA
                    .iter()
                    .find(|(t, _)| t == table)
                    .unwrap();
                assert_eq!(&names[..columns.len()], *columns, "{table}");
                assert!(names[columns.len()..].contains(&n.name), "{table}");
            }
        }
    }
}
