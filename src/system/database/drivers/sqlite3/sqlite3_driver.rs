//! Port of `system/database/drivers/sqlite3/sqlite3_driver.php`.

use crate::system::database::db_query_builder::{CiDatabase, CiQuery, CiRow, CiValue};
use rusqlite::{
    Connection, params_from_iter,
    types::{Value, ValueRef},
};
use std::sync::Mutex;

pub struct Sqlite3Database {
    connection: Mutex<Connection>,
}

impl Sqlite3Database {
    pub fn open(path: &str) -> Result<Self, String> {
        Connection::open(path)
            .map(|connection| Self {
                connection: Mutex::new(connection),
            })
            .map_err(|error| error.to_string())
    }

    pub fn open_in_memory() -> Result<Self, String> {
        Self::open(":memory:")
    }

    pub fn execute_sql(&self, sql: &str) -> Result<(), String> {
        self.connection
            .lock()
            .map_err(|_| "Database lock poisoned".to_owned())?
            .execute_batch(sql)
            .map_err(|error| error.to_string())
    }
}

impl CiDatabase for Sqlite3Database {
    fn query(&self, query: CiQuery) -> Result<Vec<Vec<CiValue>>, String> {
        let connection = self
            .connection
            .lock()
            .map_err(|_| "Database lock poisoned".to_owned())?;
        let values = query
            .bindings
            .iter()
            .map(to_sql_value)
            .collect::<Result<Vec<_>, _>>()?;
        let mut statement = connection
            .prepare(&query.sql)
            .map_err(|error| error.to_string())?;
        let column_count = statement.column_count();
        let mut rows = statement
            .query(params_from_iter(values.iter()))
            .map_err(|error| error.to_string())?;
        let mut result = Vec::new();
        while let Some(row) = rows.next().map_err(|error| error.to_string())? {
            let mut values = Vec::with_capacity(column_count);
            for index in 0..column_count {
                values.push(from_sql_value(
                    row.get_ref(index).map_err(|error| error.to_string())?,
                ));
            }
            result.push(values);
        }
        Ok(result)
    }

    fn query_rows(&self, query: CiQuery) -> Result<Vec<CiRow>, String> {
        let connection = self
            .connection
            .lock()
            .map_err(|_| "Database lock poisoned".to_owned())?;
        let values = query
            .bindings
            .iter()
            .map(to_sql_value)
            .collect::<Result<Vec<_>, _>>()?;
        let mut statement = connection
            .prepare(&query.sql)
            .map_err(|error| error.to_string())?;
        let names = statement
            .column_names()
            .into_iter()
            .map(str::to_owned)
            .collect::<Vec<_>>();
        let mut rows = statement
            .query(params_from_iter(values.iter()))
            .map_err(|error| error.to_string())?;
        let mut result = Vec::new();
        while let Some(row) = rows.next().map_err(|error| error.to_string())? {
            let mut named = CiRow::new();
            for (index, name) in names.iter().enumerate() {
                named.insert(
                    name.clone(),
                    from_sql_value(row.get_ref(index).map_err(|error| error.to_string())?),
                );
            }
            result.push(named);
        }
        Ok(result)
    }

    fn execute(&self, query: CiQuery) -> Result<u64, String> {
        let connection = self
            .connection
            .lock()
            .map_err(|_| "Database lock poisoned".to_owned())?;
        let values = query
            .bindings
            .iter()
            .map(to_sql_value)
            .collect::<Result<Vec<_>, _>>()?;
        connection
            .execute(&query.sql, params_from_iter(values.iter()))
            .map(|count| count as u64)
            .map_err(|error| error.to_string())
    }

    fn begin(&self) -> Result<(), String> {
        self.execute_sql("BEGIN TRANSACTION")
    }

    fn commit(&self) -> Result<(), String> {
        self.execute_sql("COMMIT")
    }

    fn rollback(&self) -> Result<(), String> {
        self.execute_sql("ROLLBACK")
    }
}

fn to_sql_value(value: &CiValue) -> Result<Value, String> {
    match value {
        CiValue::Null => Ok(Value::Null),
        CiValue::Integer(value) => Ok(Value::Integer(*value)),
        CiValue::Float(value) => Ok(Value::Real(*value)),
        CiValue::Boolean(value) => Ok(Value::Integer(i64::from(*value))),
        CiValue::Text(value) => Ok(Value::Text(value.clone())),
    }
}

fn from_sql_value(value: ValueRef<'_>) -> CiValue {
    match value {
        ValueRef::Null => CiValue::Null,
        ValueRef::Integer(value) => CiValue::Integer(value),
        ValueRef::Real(value) => CiValue::Float(value),
        ValueRef::Text(value) => CiValue::Text(String::from_utf8_lossy(value).into_owned()),
        ValueRef::Blob(value) => CiValue::Text(String::from_utf8_lossy(value).into_owned()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::system::database::db_query_builder::CiQueryBuilder;

    #[test]
    fn executes_and_reads_parameterized_sqlite_queries() {
        let database = Sqlite3Database::open_in_memory().unwrap();
        database
            .execute_sql("CREATE TABLE users (id INTEGER PRIMARY KEY, name TEXT NOT NULL)")
            .unwrap();
        database
            .execute(CiQuery {
                sql: "INSERT INTO users (id, name) VALUES (?, ?)".into(),
                bindings: vec![CiValue::Integer(7), CiValue::Text("Rust".into())],
            })
            .unwrap();

        let query = CiQueryBuilder::select(["id", "name"])
            .from("users")
            .where_eq("id", CiValue::Integer(7))
            .build()
            .unwrap();
        assert_eq!(
            database.query(query).unwrap(),
            vec![vec![CiValue::Integer(7), CiValue::Text("Rust".into())]]
        );

        let rows = database
            .query_rows(
                CiQueryBuilder::select(["id", "name"])
                    .from("users")
                    .where_eq("id", CiValue::Integer(7))
                    .build()
                    .unwrap(),
            )
            .unwrap();
        assert_eq!(rows[0].get("id"), Some(&CiValue::Integer(7)));
        assert_eq!(rows[0].get("name"), Some(&CiValue::Text("Rust".into())));
    }

    #[test]
    fn rolls_back_sqlite_transaction() {
        let database = Sqlite3Database::open_in_memory().unwrap();
        database
            .execute_sql("CREATE TABLE values_table (value INTEGER)")
            .unwrap();
        database.begin().unwrap();
        database
            .execute(CiQuery {
                sql: "INSERT INTO values_table (value) VALUES (?)".into(),
                bindings: vec![CiValue::Integer(1)],
            })
            .unwrap();
        database.rollback().unwrap();
        let rows = database
            .query(
                CiQueryBuilder::select(["value"])
                    .from("values_table")
                    .build()
                    .unwrap(),
            )
            .unwrap();
        assert!(rows.is_empty());
    }
}
