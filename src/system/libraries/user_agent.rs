#[derive(Clone, Debug, Default)]
pub struct CiUserAgent {
    raw: String,
    accept_language: String,
    accept_charset: String,
    referer: Option<String>,
}
impl CiUserAgent {
    pub fn parse(raw: impl Into<String>) -> Self {
        Self {
            raw: raw.into(),
            ..Self::default()
        }
    }
    pub fn with_headers(
        mut self,
        language: impl Into<String>,
        charset: impl Into<String>,
        referer: Option<String>,
    ) -> Self {
        self.accept_language = language.into();
        self.accept_charset = charset.into();
        self.referer = referer;
        self
    }
    pub fn agent_string(&self) -> &str {
        &self.raw
    }
    pub fn is_mobile(&self) -> bool {
        let v = self.raw.to_ascii_lowercase();
        ["mobile", "android", "iphone", "ipad", "windows phone"]
            .iter()
            .any(|p| v.contains(p))
    }
    pub fn is_robot(&self) -> bool {
        let v = self.raw.to_ascii_lowercase();
        ["bot", "crawler", "spider", "slurp", "bingpreview"]
            .iter()
            .any(|p| v.contains(p))
    }
    pub fn is_browser(&self) -> bool {
        !self.raw.is_empty() && !self.is_robot()
    }
    pub fn is_referral(&self) -> bool {
        self.referer.is_some()
    }
    pub fn platform(&self) -> Option<&'static str> {
        let v = self.raw.to_ascii_lowercase();
        if v.contains("windows") {
            Some("Windows")
        } else if v.contains("mac os") {
            Some("Mac OS")
        } else if v.contains("android") {
            Some("Android")
        } else if v.contains("linux") {
            Some("Linux")
        } else {
            None
        }
    }
    pub fn browser(&self) -> Option<&'static str> {
        let v = self.raw.to_ascii_lowercase();
        if v.contains("edg/") {
            Some("Edge")
        } else if v.contains("chrome/") {
            Some("Chrome")
        } else if v.contains("firefox/") {
            Some("Firefox")
        } else if v.contains("safari/") {
            Some("Safari")
        } else {
            None
        }
    }
    pub fn referrer(&self) -> Option<&str> {
        self.referer.as_deref()
    }
    pub fn languages(&self) -> Vec<&str> {
        self.accept_language
            .split(',')
            .filter_map(|p| p.split(';').next())
            .map(str::trim)
            .filter(|p| !p.is_empty())
            .collect()
    }
    pub fn charsets(&self) -> Vec<&str> {
        self.accept_charset
            .split(',')
            .filter_map(|p| p.split(';').next())
            .map(str::trim)
            .filter(|p| !p.is_empty())
            .collect()
    }
    pub fn accept_lang(&self, lang: &str) -> bool {
        self.languages()
            .iter()
            .any(|v| v.eq_ignore_ascii_case(lang))
    }
    pub fn accept_charset(&self, charset: &str) -> bool {
        self.charsets()
            .iter()
            .any(|v| v.eq_ignore_ascii_case(charset))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn detects_common_agent_details() {
        let a = CiUserAgent::parse("Mozilla/5.0 (Android) Chrome/120.0").with_headers(
            "id-ID,en;q=0.8",
            "utf-8,iso-8859-1",
            Some("https://example.test".into()),
        );
        assert!(a.is_browser());
        assert!(a.is_mobile());
        assert_eq!(a.browser(), Some("Chrome"));
        assert_eq!(a.platform(), Some("Android"));
        assert!(a.accept_lang("id-ID"));
        assert!(a.is_referral());
    }
}
