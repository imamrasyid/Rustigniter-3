//! Port of `system/database/drivers/postgre/postgre_driver.php`.

use std::sync::Mutex;

use postgres::types::ToSql;
use postgres::{Client, NoTls, Row};

use crate::system::database::db_query_builder::{CiDatabase, CiQuery, CiValue};

pub type PostgreConnection = PostgreDatabase;

pub struct PostgreDatabase {
    conn_str: String,
    client: Mutex<Option<Client>>,
}

impl PostgreDatabase {
    pub fn new(
        hostname: String,
        username: String,
        password: String,
        database: String,
        port: Option<u16>,
    ) -> Result<Self, String> {
        let conn_str = format!(
            "host={hostname} port={} user={username} password={password} dbname={database}",
            port.unwrap_or(5432)
        );
        Ok(Self {
            conn_str,
            client: Mutex::new(None),
        })
    }

    pub fn connect(
        hostname: &str,
        port: u16,
        username: &str,
        password: &str,
        database: &str,
    ) -> Result<Self, String> {
        let conn_str = format!(
            "host={hostname} port={port} user={username} password={password} dbname={database}"
        );
        let client = Client::connect(&conn_str, NoTls)
            .map_err(|e| format!("PostgreSQL connection error: {e}"))?;
        Ok(Self {
            conn_str,
            client: Mutex::new(Some(client)),
        })
    }

    fn with_client<T>(
        &self,
        f: impl FnOnce(&mut Client) -> Result<T, String>,
    ) -> Result<T, String> {
        let mut guard = self
            .client
            .lock()
            .map_err(|_| "PostgreSQL lock poisoned".to_string())?;
        if guard.is_none() {
            let client = Client::connect(&self.conn_str, NoTls)
                .map_err(|e| format!("PostgreSQL connection error: {e}"))?;
            *guard = Some(client);
        }
        let client = guard
            .as_mut()
            .ok_or_else(|| "PostgreSQL client unavailable".to_string())?;
        f(client)
    }

    /// Converts `?` placeholders to PostgreSQL `$1, $2, ...` placeholders.
    fn rewrite_placeholders(sql: &str) -> String {
        let mut out = String::with_capacity(sql.len() + 8);
        let mut idx = 1usize;
        for ch in sql.chars() {
            if ch == '?' {
                out.push('$');
                out.push_str(&idx.to_string());
                idx += 1;
            } else {
                out.push(ch);
            }
        }
        out
    }

    fn row_to_values(row: &Row) -> Vec<CiValue> {
        let mut vals = Vec::with_capacity(row.len());
        for i in 0..row.len() {
            let val = if let Ok(v) = row.try_get::<_, Option<i64>>(i) {
                v.map(CiValue::Integer).unwrap_or(CiValue::Null)
            } else if let Ok(v) = row.try_get::<_, Option<i32>>(i) {
                v.map(|x| CiValue::Integer(i64::from(x)))
                    .unwrap_or(CiValue::Null)
            } else if let Ok(v) = row.try_get::<_, Option<f64>>(i) {
                v.map(CiValue::Float).unwrap_or(CiValue::Null)
            } else if let Ok(v) = row.try_get::<_, Option<bool>>(i) {
                v.map(CiValue::Boolean).unwrap_or(CiValue::Null)
            } else if let Ok(v) = row.try_get::<_, Option<String>>(i) {
                v.map(CiValue::Text).unwrap_or(CiValue::Null)
            } else {
                CiValue::Null
            };
            vals.push(val);
        }
        vals
    }
}

enum PgParam {
    Null(Option<String>),
    Boolean(bool),
    Integer(i64),
    Float(f64),
    Text(String),
}

impl PgParam {
    fn from_ci(val: &CiValue) -> Self {
        match val {
            CiValue::Null => Self::Null(None),
            CiValue::Boolean(b) => Self::Boolean(*b),
            CiValue::Integer(i) => Self::Integer(*i),
            CiValue::Float(f) => Self::Float(*f),
            CiValue::Text(s) => Self::Text(s.clone()),
        }
    }

    fn as_to_sql(&self) -> &(dyn ToSql + Sync) {
        match self {
            Self::Null(n) => n,
            Self::Boolean(b) => b,
            Self::Integer(i) => i,
            Self::Float(f) => f,
            Self::Text(s) => s,
        }
    }
}

impl CiDatabase for PostgreDatabase {
    fn query(&self, query: CiQuery) -> Result<Vec<Vec<CiValue>>, String> {
        let rewritten = Self::rewrite_placeholders(&query.sql);
        let owned: Vec<PgParam> = query.bindings.iter().map(PgParam::from_ci).collect();
        let params: Vec<&(dyn ToSql + Sync)> = owned.iter().map(PgParam::as_to_sql).collect();
        self.with_client(|client| {
            let rows = client
                .query(&rewritten, &params)
                .map_err(|e| format!("PostgreSQL query error: {e}"))?;
            Ok(rows.iter().map(Self::row_to_values).collect())
        })
    }

    fn execute(&self, query: CiQuery) -> Result<u64, String> {
        let rewritten = Self::rewrite_placeholders(&query.sql);
        let owned: Vec<PgParam> = query.bindings.iter().map(PgParam::from_ci).collect();
        let params: Vec<&(dyn ToSql + Sync)> = owned.iter().map(PgParam::as_to_sql).collect();
        self.with_client(|client| {
            client
                .execute(&rewritten, &params)
                .map_err(|e| format!("PostgreSQL execute error: {e}"))
        })
    }

    fn begin(&self) -> Result<(), String> {
        self.with_client(|client| {
            client
                .batch_execute("BEGIN")
                .map_err(|e| format!("PostgreSQL BEGIN error: {e}"))
        })
    }

    fn commit(&self) -> Result<(), String> {
        self.with_client(|client| {
            client
                .batch_execute("COMMIT")
                .map_err(|e| format!("PostgreSQL COMMIT error: {e}"))
        })
    }

    fn rollback(&self) -> Result<(), String> {
        self.with_client(|client| {
            client
                .batch_execute("ROLLBACK")
                .map_err(|e| format!("PostgreSQL ROLLBACK error: {e}"))
        })
    }
}
