//! Port of `system/database/DB_cache.php`.

use std::collections::HashMap;

#[derive(Clone, Debug, Default)]
pub struct CiDbCache {
    entries: HashMap<String, String>,
}

impl CiDbCache {
    pub fn read(&self, key: &str) -> Option<&str> {
        self.entries.get(key).map(String::as_str)
    }

    pub fn write(&mut self, key: impl Into<String>, value: impl Into<String>) {
        self.entries.insert(key.into(), value.into());
    }

    pub fn delete(&mut self, key: &str) {
        self.entries.remove(key);
    }

    pub fn delete_all(&mut self) {
        self.entries.clear();
    }
}
