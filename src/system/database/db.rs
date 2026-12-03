//! Port of `system/database/DB.php` driver loader.

use super::db_query_builder::CiDatabase;
use super::drivers::{
    mysql::MysqlConnection, postgre::PostgreConnection, sqlite3::Sqlite3Database,
};

/// Opens a connection using a supported CI3 driver name (`sqlite`, `sqlite3`, `mysql`, `mysqli`, `postgre`, `postgres`, `pgsql`).
pub fn connect(dbdriver: &str, database: &str, dsn: &str) -> Result<Box<dyn CiDatabase>, String> {
    let host = String::from("localhost");
    let user = String::from("root");
    let pass = String::new();

    match dbdriver.to_ascii_lowercase().as_str() {
        "sqlite" | "sqlite3" => {
            let target = if !database.is_empty() {
                database
            } else if !dsn.is_empty() {
                dsn
            } else {
                ":memory:"
            };
            Ok(Box::new(Sqlite3Database::open(target)?))
        }
        "mysql" | "mysqli" => Ok(Box::new(MysqlConnection::new(
            host,
            user,
            pass,
            database.into(),
            None,
        )?)),
        "postgre" | "postgres" | "pgsql" => Ok(Box::new(PostgreConnection::new(
            host,
            user,
            pass,
            database.into(),
            None,
        )?)),
        other => Err(format!("Unsupported database driver: {other}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_sqlite3_driver() {
        let db = connect("sqlite3", ":memory:", "").unwrap();
        assert!(db.begin().is_ok());
    }

    #[test]
    fn loads_supported_ci3_driver_names() {
        for driver in [
            "sqlite", "sqlite3", "mysql", "mysqli", "postgre", "postgres", "pgsql",
        ] {
            assert!(
                connect(driver, "ci_test", "").is_ok(),
                "driver {driver} should load"
            );
        }
    }

    #[test]
    fn rejects_unregistered_driver() {
        let err = match connect("unknown_driver", "ci_test", "") {
            Ok(_) => panic!("expected error for unknown driver"),
            Err(err) => err,
        };
        assert!(err.contains("Unsupported database driver"));
    }
}
