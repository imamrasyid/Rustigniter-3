use std::borrow::Cow;

use uuid::Uuid;

/// Security helpers used by the rebuilt CI3 runtime.
#[derive(Clone, Debug)]
pub struct CiSecurity {
    csrf_token_name: String,
    csrf_token: String,
}

impl Default for CiSecurity {
    fn default() -> Self {
        Self::new("csrf_test_name")
    }
}

impl CiSecurity {
    pub fn new(token_name: impl Into<String>) -> Self {
        Self {
            csrf_token_name: token_name.into(),
            csrf_token: Uuid::new_v4().simple().to_string(),
        }
    }
    pub fn csrf_token_name(&self) -> &str {
        &self.csrf_token_name
    }
    pub fn csrf_hash(&self) -> &str {
        &self.csrf_token
    }
    pub fn regenerate_csrf(&mut self) -> &str {
        self.csrf_token = Uuid::new_v4().simple().to_string();
        &self.csrf_token
    }
    pub fn valid_csrf(&self, value: &str) -> bool {
        value == self.csrf_token
    }
    pub fn html_escape<'a>(&self, value: &'a str) -> Cow<'a, str> {
        if value
            .bytes()
            .any(|b| matches!(b, b'&' | b'<' | b'>' | b'"' | b'\''))
        {
            Cow::Owned(
                value
                    .replace('&', "&amp;")
                    .replace('<', "&lt;")
                    .replace('>', "&gt;")
                    .replace('"', "&quot;")
                    .replace('\'', "&#x27;"),
            )
        } else {
            Cow::Borrowed(value)
        }
    }
    pub fn sanitize_filename<'a>(&self, value: &'a str) -> Cow<'a, str> {
        Cow::Owned(
            value
                .chars()
                .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
                .collect(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn csrf_and_filename_helpers_work() {
        let mut security = CiSecurity::new("csrf_token");
        assert_eq!(security.csrf_token_name(), "csrf_token");
        assert!(security.valid_csrf(security.csrf_hash()));
        let old = security.csrf_hash().to_owned();
        security.regenerate_csrf();
        assert_ne!(old, security.csrf_hash());
        assert_eq!(
            security.sanitize_filename("../../invoice 01!.pdf"),
            "....invoice01.pdf"
        );
    }
}
