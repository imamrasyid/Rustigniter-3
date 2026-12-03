use crate::system::CiError;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use uuid::Uuid;

#[derive(Clone, Default)]
pub struct CiSessionStore {
    sessions: Arc<Mutex<HashMap<String, HashMap<String, String>>>>,
}

impl CiSessionStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn load(&self, session_id: &str) -> Result<CiSession, CiError> {
        let mut values = self
            .sessions
            .lock()
            .map_err(|_| CiError::Internal("Session store lock poisoned".into()))?
            .get(session_id)
            .cloned()
            .unwrap_or_default();
        let mut flash_changed = false;
        values.retain(|key, value| {
            if !key.starts_with("__ci_flash:") {
                return true;
            }
            if let Some(flash) = value.strip_prefix("__ci_flash_new:") {
                *value = format!("__ci_flash_old:{flash}");
                flash_changed = true;
                true
            } else {
                flash_changed = true;
                false
            }
        });
        Ok(CiSession {
            id: session_id.to_owned(),
            values,
            store: self.clone(),
            changed: flash_changed,
        })
    }

    pub fn load_or_create(&self, session_id: Option<&str>) -> Result<CiSession, CiError> {
        let id = session_id
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
            .unwrap_or_else(|| Uuid::new_v4().to_string());
        self.load(&id)
    }

    fn persist(&self, session: &CiSession) -> Result<(), CiError> {
        self.sessions
            .lock()
            .map_err(|_| CiError::Internal("Session store lock poisoned".into()))?
            .insert(session.id.clone(), session.values.clone());
        Ok(())
    }
}

pub struct CiSession {
    id: String,
    values: HashMap<String, String>,
    store: CiSessionStore,
    changed: bool,
}

impl CiSession {
    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn regenerate_id(&mut self, destroy_old: bool) -> Result<String, CiError> {
        let new_id = Uuid::new_v4().to_string();
        let mut sessions = self
            .store
            .sessions
            .lock()
            .map_err(|_| CiError::Internal("Session store lock poisoned".into()))?;
        if destroy_old {
            sessions.remove(&self.id);
        } else {
            sessions.insert(self.id.clone(), self.values.clone());
        }
        self.id = new_id.clone();
        self.changed = true;
        Ok(new_id)
    }

    pub fn cookie_header(&self) -> String {
        format!("ci_session={}; Path=/; HttpOnly; SameSite=Lax", self.id)
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.values.get(key).map(String::as_str)
    }

    pub fn set(&mut self, key: impl Into<String>, value: impl Into<String>) {
        self.values.insert(key.into(), value.into());
        self.changed = true;
    }

    pub fn set_flashdata(&mut self, key: impl Into<String>, value: impl Into<String>) {
        self.values.insert(
            format!("__ci_flash:{}", key.into()),
            format!("__ci_flash_new:{}", value.into()),
        );
        self.changed = true;
    }

    pub fn flashdata(&self, key: &str) -> Option<&str> {
        self.values
            .get(&format!("__ci_flash:{key}"))
            .and_then(|value| value.strip_prefix("__ci_flash_old:"))
    }

    pub fn keep_flashdata(&mut self, key: &str) {
        if let Some(value) = self.values.get_mut(&format!("__ci_flash:{key}"))
            && let Some(flash) = value.strip_prefix("__ci_flash_old:")
        {
            *value = format!("__ci_flash_new:{flash}");
            self.changed = true;
        }
    }

    pub fn remove(&mut self, key: &str) -> Option<String> {
        let value = self.values.remove(key);
        self.changed |= value.is_some();
        value
    }

    pub fn clear(&mut self) {
        self.values.clear();
        self.changed = true;
    }

    pub fn commit(&self) -> Result<(), CiError> {
        if self.changed {
            self.store.persist(self)
        } else {
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn persists_and_reads_session_values() {
        let store = CiSessionStore::new();
        let mut session = store.load("session-1").unwrap();
        session.set("user_id", "42");
        session.commit().unwrap();

        let restored = store.load("session-1").unwrap();
        assert_eq!(restored.id(), "session-1");
        assert_eq!(restored.get("user_id"), Some("42"));
    }

    #[test]
    fn removes_and_clears_values() {
        let store = CiSessionStore::new();
        let mut session = store.load("session-2").unwrap();
        session.set("a", "1");
        session.set("b", "2");
        assert_eq!(session.remove("a"), Some("1".into()));
        session.clear();
        session.commit().unwrap();
        assert_eq!(store.load("session-2").unwrap().get("b"), None);
    }

    #[test]
    fn creates_cookie_header_for_new_session() {
        let session = CiSessionStore::new().load_or_create(None).unwrap();
        assert!(session.cookie_header().starts_with("ci_session="));
        assert!(session.cookie_header().contains("HttpOnly"));
    }

    #[test]
    fn regenerates_session_id_without_losing_values() {
        let store = CiSessionStore::new();
        let mut session = store.load("old-id").unwrap();
        session.set("user", "42");
        let new_id = session.regenerate_id(true).unwrap();
        session.commit().unwrap();
        assert_ne!(new_id, "old-id");
        assert_eq!(store.load(&new_id).unwrap().get("user"), Some("42"));
        assert_eq!(store.load("old-id").unwrap().get("user"), None);
    }

    #[test]
    fn flashdata_lives_for_one_following_request_and_can_be_kept() {
        let store = CiSessionStore::new();
        let mut first = store.load("flash-1").unwrap();
        first.set_flashdata("notice", "saved");
        first.commit().unwrap();

        let mut second = store.load("flash-1").unwrap();
        assert_eq!(second.flashdata("notice"), Some("saved"));
        second.keep_flashdata("notice");
        second.commit().unwrap();

        let third = store.load("flash-1").unwrap();
        assert_eq!(third.flashdata("notice"), Some("saved"));
        third.commit().unwrap();
        let fourth = store.load("flash-1").unwrap();
        assert_eq!(fourth.flashdata("notice"), None);
        fourth.commit().unwrap();
    }
}
