//! Port of `system/database/DB_driver.php`.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CiDbDriverInfo {
    pub dbdriver: String,
    pub hostname: String,
    pub database: String,
    pub char_set: String,
    pub dbcollat: String,
}

impl Default for CiDbDriverInfo {
    fn default() -> Self {
        Self {
            dbdriver: "sqlite3".into(),
            hostname: "localhost".into(),
            database: String::new(),
            char_set: "utf8".into(),
            dbcollat: "utf8_general_ci".into(),
        }
    }
}
