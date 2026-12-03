use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

type CacheEntry = (String, Option<Instant>);

#[derive(Clone, Default)]
pub struct CiCache {
    entries: Arc<Mutex<HashMap<String, CacheEntry>>>,
}

#[derive(Clone, Debug)]
pub struct CiFileCache {
    directory: PathBuf,
}

impl CiFileCache {
    pub fn new(directory: impl Into<PathBuf>) -> Result<Self, String> {
        let directory = directory.into();
        std::fs::create_dir_all(&directory).map_err(|error| error.to_string())?;
        Ok(Self { directory })
    }

    fn path(&self, key: &str) -> PathBuf {
        self.directory.join(safe_key(key))
    }

    pub fn save(&self, key: &str, value: &str, ttl: u64) -> Result<(), String> {
        let expiry = if ttl == 0 {
            0
        } else {
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_err(|error| error.to_string())?
                .as_secs()
                + ttl
        };
        std::fs::write(self.path(key), format!("{expiry}\n{value}"))
            .map_err(|error| error.to_string())
    }

    pub fn get(&self, key: &str) -> Result<Option<String>, String> {
        let path = self.path(key);
        let Ok(content) = std::fs::read_to_string(&path) else {
            return Ok(None);
        };
        let Some((expiry, value)) = content.split_once('\n') else {
            return Ok(None);
        };
        let expired = expiry.parse::<u64>().unwrap_or(1) != 0
            && std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_err(|error| error.to_string())?
                .as_secs()
                >= expiry.parse().unwrap_or(0);
        if expired {
            let _ = std::fs::remove_file(path);
            return Ok(None);
        }
        Ok(Some(value.to_owned()))
    }

    pub fn delete(&self, key: &str) -> Result<bool, String> {
        match std::fs::remove_file(self.path(key)) {
            Ok(()) => Ok(true),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
            Err(error) => Err(error.to_string()),
        }
    }

    pub fn clean(&self) -> Result<(), String> {
        for entry in std::fs::read_dir(&self.directory).map_err(|error| error.to_string())? {
            let path = entry.map_err(|error| error.to_string())?.path();
            if path.is_file() {
                std::fs::remove_file(path).map_err(|error| error.to_string())?;
            }
        }
        Ok(())
    }
}

fn safe_key(key: &str) -> String {
    key.bytes()
        .map(|byte| {
            if byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-' {
                byte as char
            } else {
                '_'
            }
        })
        .collect()
}

impl CiCache {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get(&self, key: &str) -> Option<String> {
        let mut entries = self.entries.lock().ok()?;
        let expired = entries
            .get(key)
            .and_then(|(_, expiry)| *expiry)
            .is_some_and(|expiry| expiry <= Instant::now());
        if expired {
            entries.remove(key);
            return None;
        }
        entries.get(key).map(|(value, _)| value.clone())
    }

    pub fn save(&self, key: impl Into<String>, value: impl Into<String>, ttl: u64) -> bool {
        let expiry = (ttl > 0).then(|| Instant::now() + Duration::from_secs(ttl));
        self.entries
            .lock()
            .map(|mut entries| {
                entries.insert(key.into(), (value.into(), expiry));
                true
            })
            .unwrap_or(false)
    }

    pub fn delete(&self, key: &str) -> bool {
        self.entries
            .lock()
            .map(|mut entries| entries.remove(key).is_some())
            .unwrap_or(false)
    }

    pub fn clean(&self) -> bool {
        self.entries
            .lock()
            .map(|mut entries| {
                entries.clear();
                true
            })
            .unwrap_or(false)
    }

    pub fn is_supported(&self, _driver: &str) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stores_reads_and_deletes_values() {
        let cache = CiCache::new();
        assert!(cache.save("key", "value", 60));
        assert_eq!(cache.get("key"), Some("value".into()));
        assert!(cache.delete("key"));
        assert_eq!(cache.get("key"), None);
    }

    #[test]
    fn zero_ttl_means_no_expiration() {
        let cache = CiCache::new();
        cache.save("key", "value", 0);
        assert_eq!(cache.get("key"), Some("value".into()));
    }

    #[test]
    fn file_cache_persists_values() {
        let directory = std::env::temp_dir().join(format!("ci-cache-{}", uuid::Uuid::new_v4()));
        let cache = CiFileCache::new(&directory).unwrap();
        cache.save("user/id", "42", 0).unwrap();
        assert_eq!(cache.get("user/id").unwrap(), Some("42".into()));
        assert!(cache.delete("user/id").unwrap());
        cache.clean().unwrap();
        let _ = std::fs::remove_dir(&directory);
    }
}
