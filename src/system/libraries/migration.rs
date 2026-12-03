use crate::system::{CiDatabase, CiQuery, CiValue};
use std::sync::Arc;

pub trait CiMigration: Send + Sync {
    fn version(&self) -> u64;
    fn up(&self, database: &dyn CiDatabase) -> Result<(), String>;
    fn down(&self, database: &dyn CiDatabase) -> Result<(), String>;
}
pub struct CiMigrator {
    database: Arc<dyn CiDatabase>,
    migrations: Vec<Box<dyn CiMigration>>,
}
impl CiMigrator {
    pub fn new(database: Arc<dyn CiDatabase>) -> Result<Self, String> {
        database.execute(CiQuery {
            sql: "CREATE TABLE IF NOT EXISTS ci_migrations (version INTEGER PRIMARY KEY)".into(),
            bindings: vec![],
        })?;
        Ok(Self {
            database,
            migrations: vec![],
        })
    }
    pub fn register(&mut self, migration: impl CiMigration + 'static) {
        self.migrations.push(Box::new(migration));
        self.migrations.sort_by_key(|m| m.version());
    }
    pub fn current(&self) -> Result<u64, String> {
        let rows = self.database.query(CiQuery {
            sql: "SELECT COALESCE(MAX(version), 0) FROM ci_migrations".into(),
            bindings: vec![],
        })?;
        Ok(rows
            .first()
            .and_then(|r| r.first())
            .and_then(|v| match v {
                CiValue::Integer(n) => (*n).try_into().ok(),
                _ => None,
            })
            .unwrap_or(0))
    }
    pub fn migrate(&self) -> Result<u64, String> {
        let current = self.current()?;
        for migration in self.migrations.iter().filter(|m| m.version() > current) {
            self.database.begin()?;
            let result = migration.up(self.database.as_ref()).and_then(|_| {
                self.database
                    .execute(CiQuery {
                        sql: "INSERT INTO ci_migrations (version) VALUES (?)".into(),
                        bindings: vec![CiValue::Integer(migration.version() as i64)],
                    })
                    .map(|_| ())
            });
            if let Err(error) = result {
                let _ = self.database.rollback();
                return Err(error);
            }
            self.database.commit()?;
        }
        self.current()
    }
    pub fn rollback(&self) -> Result<u64, String> {
        let current = self.current()?;
        if let Some(migration) = self.migrations.iter().find(|m| m.version() == current) {
            self.database.begin()?;
            let result = migration.down(self.database.as_ref()).and_then(|_| {
                self.database
                    .execute(CiQuery {
                        sql: "DELETE FROM ci_migrations WHERE version = ?".into(),
                        bindings: vec![CiValue::Integer(current as i64)],
                    })
                    .map(|_| ())
            });
            if let Err(error) = result {
                let _ = self.database.rollback();
                return Err(error);
            }
            self.database.commit()?;
        }
        self.current()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::system::Sqlite3Database;
    struct CreateUsers;
    impl CiMigration for CreateUsers {
        fn version(&self) -> u64 {
            1
        }
        fn up(&self, db: &dyn CiDatabase) -> Result<(), String> {
            db.execute(CiQuery {
                sql: "CREATE TABLE users (id INTEGER)".into(),
                bindings: vec![],
            })
            .map(|_| ())
        }
        fn down(&self, db: &dyn CiDatabase) -> Result<(), String> {
            db.execute(CiQuery {
                sql: "DROP TABLE users".into(),
                bindings: vec![],
            })
            .map(|_| ())
        }
    }
    #[test]
    fn applies_and_rolls_back_versions() {
        let db = Arc::new(Sqlite3Database::open_in_memory().unwrap());
        let mut m = CiMigrator::new(db).unwrap();
        m.register(CreateUsers);
        assert_eq!(m.migrate().unwrap(), 1);
        assert_eq!(m.rollback().unwrap(), 0);
    }
}
