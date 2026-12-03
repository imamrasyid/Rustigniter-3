//! Port of `system/libraries/Trackback.php`.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CiTrackbackData {
    pub ping_url: String,
    pub url: String,
    pub title: String,
    pub excerpt: String,
    pub blog_name: String,
    pub charset: String,
}

#[derive(Clone, Debug, Default)]
pub struct CiTrackback {
    errors: Vec<String>,
}

impl CiTrackback {
    pub fn validate_url(&mut self, url: &str) -> bool {
        let valid = url.starts_with("http://") || url.starts_with("https://");
        if !valid {
            self.errors.push("Invalid URL".into());
        }
        valid
    }

    pub fn display_errors(&self) -> &[String] {
        &self.errors
    }
}
