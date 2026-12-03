//! Port of `application/config/migration.php`.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CiMigrationConfig {
    pub migration_enabled: bool,
    pub migration_type: String,
    pub migration_table: String,
    pub migration_auto_latest: bool,
    pub migration_version: u64,
    pub migration_path: String,
}

impl Default for CiMigrationConfig {
    fn default() -> Self {
        Self {
            migration_enabled: false,
            migration_type: "timestamp".into(),
            migration_table: "migrations".into(),
            migration_auto_latest: false,
            migration_version: 0,
            migration_path: "application/migrations/".into(),
        }
    }
}
