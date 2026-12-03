//! Port of `system/database/drivers/mysql/mysql_driver.php`.

use std::sync::Mutex;

use mysql::prelude::Queryable;
use mysql::{OptsBuilder, Pool, PooledConn, Row, Value};

use crate::system::database::db_query_builder::{CiDatabase, CiQuery, CiValue};

pub type MysqlConnection = MysqlDatabase;

pub struct MysqlDatabase {
    pool: Pool,
    conn: Mutex<Option<PooledConn>>,
}

impl MysqlDatabase {
    pub fn new(
        hostname: String,
        username: String,
        password: String,
        database: String,
        port: Option<u16>,
    ) -> Result<Self, String> {
        Self::connect(
            &hostname,
            port.unwrap_or(3306),
            &username,
            &password,
            &database,
        )
    }

    pub fn connect(
        hostname: &str,
        port: u16,
        username: &str,
        password: &str,
        database: &str,
    ) -> Result<Self, String> {
        let constraints = mysql::PoolConstraints::new(0, 10)
            .ok_or_else(|| "Invalid MySQL pool constraints".to_string())?;
        let opts = OptsBuilder::new()
            .ip_or_hostname(Some(hostname))
            .tcp_port(port)
            .user(Some(username))
            .pass(Some(password))
            .db_name(if database.is_empty() {
                None
            } else {
                Some(database)
            })
            .pool_opts(mysql::PoolOpts::default().with_constraints(constraints));
        let pool = Pool::new(opts).map_err(|e| format!("MySQL error: {e}"))?;
        Ok(Self {
            pool,
            conn: Mutex::new(None),
        })
    }

    fn with_conn<T>(
        &self,
        f: impl FnOnce(&mut PooledConn) -> Result<T, String>,
    ) -> Result<T, String> {
        let mut guard = self
            .conn
            .lock()
            .map_err(|_| "MySQL connection lock poisoned".to_string())?;
        if let Some(conn) = guard.as_mut() {
            return f(conn);
        }
        let mut conn = self
            .pool
            .get_conn()
            .map_err(|e| format!("MySQL connection error: {e}"))?;
        f(&mut conn)
    }

    fn to_mysql_value(val: &CiValue) -> Value {
        match val {
            CiValue::Null => Value::NULL,
            CiValue::Boolean(b) => Value::Int(i64::from(*b)),
            CiValue::Integer(i) => Value::Int(*i),
            CiValue::Float(f) => Value::Double(*f),
            CiValue::Text(s) => Value::Bytes(s.as_bytes().to_vec()),
        }
    }

    fn from_mysql_value(val: Value) -> CiValue {
        match val {
            Value::NULL => CiValue::Null,
            Value::Int(i) => CiValue::Integer(i),
            Value::UInt(u) => CiValue::Integer(u as i64),
            Value::Float(f) => CiValue::Float(f64::from(f)),
            Value::Double(d) => CiValue::Float(d),
            Value::Bytes(b) => CiValue::Text(String::from_utf8_lossy(&b).into_owned()),
            other => CiValue::Text(format!("{other:?}")),
        }
    }
}

impl CiDatabase for MysqlDatabase {
    fn query(&self, query: CiQuery) -> Result<Vec<Vec<CiValue>>, String> {
        let params: Vec<Value> = query.bindings.iter().map(Self::to_mysql_value).collect();
        self.with_conn(|conn| {
            let rows: Vec<Row> = conn
                .exec(&query.sql, params)
                .map_err(|e| format!("MySQL query error: {e}"))?;
            let mut out = Vec::with_capacity(rows.len());
            for row in rows {
                let mut vals = Vec::with_capacity(row.len());
                for idx in 0..row.len() {
                    let val = row.get::<Value, _>(idx).unwrap_or(Value::NULL);
                    vals.push(Self::from_mysql_value(val));
                }
                out.push(vals);
            }
            Ok(out)
        })
    }

    fn execute(&self, query: CiQuery) -> Result<u64, String> {
        let params: Vec<Value> = query.bindings.iter().map(Self::to_mysql_value).collect();
        self.with_conn(|conn| {
            conn.exec_drop(&query.sql, params)
                .map_err(|e| format!("MySQL execute error: {e}"))?;
            Ok(conn.affected_rows())
        })
    }

    fn begin(&self) -> Result<(), String> {
        let mut guard = self
            .conn
            .lock()
            .map_err(|_| "MySQL connection lock poisoned".to_string())?;
        if guard.is_none() {
            let conn = self
                .pool
                .get_conn()
                .map_err(|e| format!("MySQL connection error: {e}"))?;
            *guard = Some(conn);
        }
        if let Some(conn) = guard.as_mut() {
            conn.query_drop("BEGIN")
                .map_err(|e| format!("MySQL BEGIN error: {e}"))?;
        }
        Ok(())
    }

    fn commit(&self) -> Result<(), String> {
        let mut guard = self
            .conn
            .lock()
            .map_err(|_| "MySQL connection lock poisoned".to_string())?;
        if let Some(conn) = guard.as_mut() {
            conn.query_drop("COMMIT")
                .map_err(|e| format!("MySQL COMMIT error: {e}"))?;
        }
        *guard = None;
        Ok(())
    }

    fn rollback(&self) -> Result<(), String> {
        let mut guard = self
            .conn
            .lock()
            .map_err(|_| "MySQL connection lock poisoned".to_string())?;
        if let Some(conn) = guard.as_mut() {
            conn.query_drop("ROLLBACK")
                .map_err(|e| format!("MySQL ROLLBACK error: {e}"))?;
        }
        *guard = None;
        Ok(())
    }
}
