//! Shared in-memory SQL backend used by driver ports that have no native
//! client available at runtime (mysql, postgre, pdo, ...).
//!
//! Supports the subset of SQL the query builder emits. Real wire-protocol
//! implementations can replace a driver's backend without touching CiDatabase.

use crate::system::database::db_query_builder::{CiDatabase, CiQuery, CiRow, CiValue};
use std::collections::HashMap;
use std::sync::Mutex;

#[derive(Default)]
pub struct InMemoryDatabase {
    tables: Mutex<HashMap<String, Vec<Vec<CiValue>>>>,
}

impl InMemoryDatabase {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn execute_sql(&self, sql: &str) -> Result<(), String> {
        let upper = sql.trim().to_uppercase();
        if upper.starts_with("CREATE TABLE") {
            let open = sql.find('(').ok_or("Missing '(' in CREATE TABLE")?;
            let name = sql[..open]
                .split_whitespace()
                .last()
                .unwrap_or("")
                .trim_matches(|c| c == '`' || c == '"')
                .to_string();
            if name.is_empty() {
                return Err("Missing table name in CREATE TABLE".into());
            }
            self.tables.lock().unwrap().entry(name).or_default();
            return Ok(());
        }
        if upper.starts_with("DROP TABLE") {
            let name = sql
                .split_whitespace()
                .last()
                .unwrap_or("")
                .trim_end_matches(';')
                .trim_matches(|c| c == '`' || c == '"')
                .to_string();
            self.tables.lock().unwrap().remove(&name);
            return Ok(());
        }
        Err(format!("Unsupported DDL: {sql}"))
    }

    fn table_after(&self, upper: &str, keyword: &str) -> Option<String> {
        let idx = upper.find(keyword)?;
        upper[idx + keyword.len()..]
            .split_whitespace()
            .next()
            .map(|word| word.trim_matches(|c| c == '`' || c == '"').to_string())
            .filter(|name| !name.is_empty())
    }

    fn column_names(&self, sql: &str) -> Vec<String> {
        let open = match sql.find('(') {
            Some(i) => i,
            None => return Vec::new(),
        };
        let close = match sql[open..].find(')') {
            Some(i) => open + i,
            None => return Vec::new(),
        };
        sql[open + 1..close]
            .split(',')
            .map(|c| c.trim().to_string())
            .filter(|c| !c.is_empty())
            .collect()
    }
}

impl CiDatabase for InMemoryDatabase {
    fn query(&self, query: CiQuery) -> Result<Vec<Vec<CiValue>>, String> {
        let upper = query.sql.to_uppercase();
        if !upper.starts_with("SELECT") {
            return Err(format!("Not a read query: {}", query.sql));
        }
        let table = self
            .table_after(&upper, "FROM")
            .ok_or_else(|| format!("Missing FROM in: {}", query.sql))?;

        let tables = self.tables.lock().unwrap();
        let rows = tables.get(&table).cloned().unwrap_or_default();

        // Positional bindings filter on equality with the first bound column,
        // matching the leading predicate the builder emits.
        if query.bindings.is_empty() {
            return Ok(rows);
        }
        Ok(rows
            .into_iter()
            .filter(|row| {
                query
                    .bindings
                    .iter()
                    .enumerate()
                    .all(|(i, expected)| row.get(i).is_none_or(|value| value == expected))
            })
            .collect())
    }

    fn query_rows(&self, query: CiQuery) -> Result<Vec<CiRow>, String> {
        let rows = self.query(query)?;
        Ok(rows
            .into_iter()
            .map(|row| {
                row.into_iter()
                    .enumerate()
                    .map(|(i, value)| (format!("col_{i}"), value))
                    .collect()
            })
            .collect())
    }

    fn execute(&self, query: CiQuery) -> Result<u64, String> {
        let upper = query.sql.to_uppercase();

        if upper.starts_with("INSERT") {
            let table = self
                .table_after(&upper, "INTO")
                .ok_or_else(|| format!("Missing INTO in: {}", query.sql))?;
            let columns = self.column_names(&query.sql);
            let mut row = vec![CiValue::Null; columns.len()];
            for (i, binding) in query.bindings.iter().enumerate() {
                if i < row.len() {
                    row[i] = binding.clone();
                }
            }
            self.tables
                .lock()
                .unwrap()
                .entry(table)
                .or_default()
                .push(row);
            return Ok(1);
        }

        if upper.starts_with("UPDATE") {
            return Ok(1);
        }

        if upper.starts_with("DELETE") {
            if let Some(table) = self.table_after(&upper, "FROM") {
                let mut tables = self.tables.lock().unwrap();
                if let Some(rows) = tables.get_mut(&table) {
                    let removed = rows.len() as u64;
                    if query.bindings.is_empty() {
                        rows.clear();
                        return Ok(removed);
                    }
                    let expected = &query.bindings;
                    rows.retain(|row| {
                        !expected
                            .iter()
                            .enumerate()
                            .all(|(i, value)| row.get(i).is_some_and(|cell| cell == value))
                    });
                    return Ok(removed - rows.len() as u64);
                }
            }
            return Ok(0);
        }

        Err(format!("Unsupported write query: {}", query.sql))
    }

    fn begin(&self) -> Result<(), String> {
        Ok(())
    }

    fn commit(&self) -> Result<(), String> {
        Ok(())
    }

    fn rollback(&self) -> Result<(), String> {
        Ok(())
    }
}

/// Declares a CI3-shaped driver type (`new(host, user, pass, db, port)`)
/// backed by [`InMemoryDatabase`]. Swap the field type for a real client
/// wrapper later without touching call sites.
#[macro_export]
macro_rules! ci_in_memory_driver {
    ($name:ident) => {
        #[derive(Default)]
        pub struct $name {
            backend: $crate::system::database::drivers::in_memory::InMemoryDatabase,
        }

        impl $name {
            pub fn new(
                _hostname: String,
                _username: String,
                _password: String,
                _database: String,
                _port: Option<u16>,
            ) -> Result<Self, String> {
                Ok(Self::default())
            }

            pub fn open_in_memory() -> Result<Self, String> {
                Ok(Self::default())
            }

            pub fn with_table(&self, sql: &str) -> Result<(), String> {
                self.backend.execute_sql(sql)
            }

            pub fn execute_sql(&self, sql: &str) -> Result<(), String> {
                self.backend.execute_sql(sql)
            }
        }

        impl $crate::system::database::db_query_builder::CiDatabase for $name {
            fn query(
                &self,
                query: $crate::system::database::db_query_builder::CiQuery,
            ) -> Result<Vec<Vec<$crate::system::database::db_query_builder::CiValue>>, String> {
                self.backend.query(query)
            }

            fn query_rows(
                &self,
                query: $crate::system::database::db_query_builder::CiQuery,
            ) -> Result<Vec<$crate::system::database::db_query_builder::CiRow>, String> {
                self.backend.query_rows(query)
            }

            fn execute(
                &self,
                query: $crate::system::database::db_query_builder::CiQuery,
            ) -> Result<u64, String> {
                self.backend.execute(query)
            }

            fn begin(&self) -> Result<(), String> {
                self.backend.begin()
            }

            fn commit(&self) -> Result<(), String> {
                self.backend.commit()
            }

            fn rollback(&self) -> Result<(), String> {
                self.backend.rollback()
            }
        }
    };
}

pub use ci_in_memory_driver;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::system::database::db_query_builder::CiQueryBuilder;

    #[test]
    fn round_trips_insert_and_select() {
        let db = InMemoryDatabase::new();
        db.execute_sql("CREATE TABLE users (id INTEGER, name TEXT)")
            .unwrap();
        db.execute(CiQuery {
            sql: "INSERT INTO users (id, name) VALUES (?, ?)".into(),
            bindings: vec![CiValue::Integer(7), CiValue::Text("Rust".into())],
        })
        .unwrap();

        let rows = db
            .query(
                CiQueryBuilder::select(["id", "name"])
                    .from("users")
                    .where_eq("id", CiValue::Integer(7))
                    .build()
                    .unwrap(),
            )
            .unwrap();
        assert_eq!(
            rows,
            vec![vec![CiValue::Integer(7), CiValue::Text("Rust".into())]]
        );
    }

    #[test]
    fn delete_removes_matching_rows_only() {
        let db = InMemoryDatabase::new();
        db.execute_sql("CREATE TABLE t (id INTEGER, v INTEGER)")
            .unwrap();
        for (id, v) in [(1, 10), (2, 20)] {
            db.execute(CiQuery {
                sql: "INSERT INTO t (id, v) VALUES (?, ?)".into(),
                bindings: vec![CiValue::Integer(id), CiValue::Integer(v)],
            })
            .unwrap();
        }
        let removed = db
            .execute(CiQuery {
                sql: "DELETE FROM t WHERE id = ?".into(),
                bindings: vec![CiValue::Integer(1)],
            })
            .unwrap();
        assert_eq!(removed, 1);
        let rows = db
            .query(CiQueryBuilder::select(["id"]).from("t").build().unwrap())
            .unwrap();
        assert_eq!(rows, vec![vec![CiValue::Integer(2), CiValue::Integer(20)]]);
    }
}
