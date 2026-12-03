//! Port of `application/config/database.php`.

use crate::system::CiDatabase;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CiDatabaseConfig {
    pub dsn: String,
    pub hostname: String,
    pub username: String,
    pub password: String,
    pub database: String,
    pub dbdriver: String,
    pub dbprefix: String,
    pub pconnect: bool,
    pub db_debug: bool,
    pub stricton: bool,
}

impl Default for CiDatabaseConfig {
    fn default() -> Self {
        Self {
            dsn: String::new(),
            hostname: "localhost".into(),
            username: String::new(),
            password: String::new(),
            database: String::new(),
            dbdriver: "mysqli".into(),
            dbprefix: String::new(),
            pconnect: false,
            db_debug: true,
            stricton: false,
        }
    }
}

impl CiDatabaseConfig {
    pub fn from_file(path: impl AsRef<std::path::Path>) -> Result<Self, String> {
        let source = std::fs::read_to_string(path).map_err(|error| error.to_string())?;
        Self::from_php_source(&source)
    }

    pub fn from_php_source(source: &str) -> Result<Self, String> {
        let mut config = Self::default();
        for (field, target) in [
            ("dsn", &mut config.dsn),
            ("hostname", &mut config.hostname),
            ("username", &mut config.username),
            ("password", &mut config.password),
            ("database", &mut config.database),
            ("dbdriver", &mut config.dbdriver),
            ("dbprefix", &mut config.dbprefix),
        ] {
            if let Some(value) = php_array_string(source, field) {
                *target = value;
            }
        }
        if let Some(value) = php_array_bool(source, "pconnect") {
            config.pconnect = value;
        }
        if let Some(value) = php_array_bool(source, "db_debug") {
            config.db_debug = value;
        }
        if let Some(value) = php_array_bool(source, "stricton") {
            config.stricton = value;
        }
        Ok(config)
    }

    pub fn from_env() -> Self {
        let mut config = Self::default();
        config.apply_env();
        config
    }

    pub fn from_file_with_env(path: impl AsRef<std::path::Path>) -> Result<Self, String> {
        let mut config = Self::from_file(path)?;
        config.apply_env();
        Ok(config)
    }

    fn apply_env(&mut self) {
        macro_rules! value {
            ($field:ident, $name:literal) => {
                if let Ok(value) = std::env::var($name) {
                    self.$field = value;
                }
            };
        }
        value!(dsn, "CI_DB_DSN");
        value!(hostname, "CI_DB_HOSTNAME");
        value!(username, "CI_DB_USERNAME");
        value!(password, "CI_DB_PASSWORD");
        value!(database, "CI_DB_DATABASE");
        value!(dbdriver, "CI_DB_DRIVER");
        value!(dbprefix, "CI_DB_PREFIX");
        if let Ok(value) = std::env::var("CI_DB_DEBUG") {
            self.db_debug = value != "0" && !value.eq_ignore_ascii_case("false");
        }
        if let Ok(value) = std::env::var("CI_DB_STRICTON") {
            self.stricton = value == "1" || value.eq_ignore_ascii_case("true");
        }
    }

    pub fn connect(&self) -> Result<Box<dyn CiDatabase>, String> {
        match self.dbdriver.as_str() {
            "mysql" | "mysqli" => {
                let db =
                    crate::system::database::drivers::mysql::mysql_driver::MysqlDatabase::connect(
                        &self.hostname,
                        3306,
                        &self.username,
                        &self.password,
                        &self.database,
                    )
                    .map_err(|e| e.to_string())?;
                Ok(Box::new(db))
            }
            "postgre" | "pgsql" => {
                let db = crate::system::database::drivers::postgre::postgre_driver::PostgreDatabase::connect(
                    &self.hostname,
                    5432,
                    &self.username,
                    &self.password,
                    &self.database,
                )
                .map_err(|e| e.to_string())?;
                Ok(Box::new(db))
            }
            _ => crate::system::database::db::connect(&self.dbdriver, &self.database, &self.dsn),
        }
    }
}

fn php_array_string(source: &str, key: &str) -> Option<String> {
    let marker = format!("'{key}'");
    let start = source.find(&marker)?;
    let remainder = &source[start + marker.len()..];
    let quote_start = remainder.find('\'')? + 1;
    let value = &remainder[quote_start..];
    Some(value.split('\'').next()?.to_owned())
}

fn php_array_bool(source: &str, key: &str) -> Option<bool> {
    let marker = format!("'{key}'");
    let start = source.find(&marker)?;
    let remainder = &source[start + marker.len()..];
    let value = remainder.split("=>").nth(1)?.trim_start();
    if value.starts_with("TRUE") || value.starts_with("true") {
        Some(true)
    } else if value.starts_with("FALSE") || value.starts_with("false") {
        Some(false)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_ci3_database_config() {
        let config = CiDatabaseConfig::default();
        assert_eq!(config.dbdriver, "mysqli");
        assert_eq!(config.hostname, "localhost");
        assert!(!config.pconnect);
    }

    #[test]
    fn sqlite_driver_connects_in_memory() {
        let config = CiDatabaseConfig {
            dbdriver: "sqlite3".into(),
            ..Default::default()
        };
        assert!(config.connect().is_ok());
    }

    #[test]
    fn unsupported_driver_is_explicit() {
        // Default config uses mysqli which is now supported.
        // Test that truly unregistered drivers are rejected.
        let cfg = CiDatabaseConfig {
            dbdriver: "postgresql".to_string(),
            ..Default::default()
        };
        match cfg.connect() {
            Ok(_) => panic!("postgresql must not connect"),
            Err(error) => assert!(
                error.contains("Unsupported database driver"),
                "got: {error}"
            ),
        }
    }

    #[test]
    fn parses_ci3_php_database_array() {
        let source = r#"
            $db['default'] = array(
                'hostname' => 'db.internal',
                'username' => 'app',
                'password' => 'secret',
                'database' => 'app_db',
                'dbdriver' => 'mysqli',
                'dbprefix' => 'ci_',
                'pconnect' => FALSE,
                'db_debug' => TRUE,
                'stricton' => TRUE
            );
        "#;
        let config = CiDatabaseConfig::from_php_source(source).unwrap();
        assert_eq!(config.hostname, "db.internal");
        assert_eq!(config.username, "app");
        assert_eq!(config.database, "app_db");
        assert_eq!(config.dbprefix, "ci_");
        assert!(config.db_debug);
        assert!(config.stricton);
    }
}
