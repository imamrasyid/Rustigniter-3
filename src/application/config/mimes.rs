use std::collections::HashMap;

#[derive(Clone, Debug)]
pub struct CiMimes {
    map: HashMap<String, Vec<String>>,
}
impl Default for CiMimes {
    fn default() -> Self {
        let mut map = HashMap::new();
        for (ext, mime) in [
            ("txt", "text/plain"),
            ("html", "text/html"),
            ("json", "application/json"),
            ("pdf", "application/pdf"),
            ("jpg", "image/jpeg"),
            ("jpeg", "image/jpeg"),
            ("png", "image/png"),
            ("gif", "image/gif"),
            ("zip", "application/zip"),
            ("csv", "text/csv"),
        ] {
            map.entry(ext.into())
                .or_insert_with(Vec::new)
                .push(mime.into());
        }
        Self { map }
    }
}
impl CiMimes {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn register(&mut self, extension: impl Into<String>, mime: impl Into<String>) {
        self.map
            .entry(
                extension
                    .into()
                    .trim_start_matches('.')
                    .to_ascii_lowercase(),
            )
            .or_default()
            .push(mime.into());
    }
    pub fn get(&self, extension: &str) -> &[String] {
        self.map
            .get(
                extension
                    .trim_start_matches('.')
                    .to_ascii_lowercase()
                    .as_str(),
            )
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }
    pub fn extension_for(&self, mime: &str) -> Option<&str> {
        self.map
            .iter()
            .find(|(_, values)| values.iter().any(|value| value.eq_ignore_ascii_case(mime)))
            .map(|(extension, _)| extension.as_str())
    }
    pub fn matches(&self, extension: &str, mime: &str) -> bool {
        self.get(extension)
            .iter()
            .any(|value| value.eq_ignore_ascii_case(mime))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn resolves_common_mimes() {
        let mut m = CiMimes::new();
        assert!(m.matches(".json", "application/json"));
        assert_eq!(m.extension_for("image/png"), Some("png"));
        m.register("webp", "image/webp");
        assert!(m.matches("webp", "image/webp"));
    }
}
