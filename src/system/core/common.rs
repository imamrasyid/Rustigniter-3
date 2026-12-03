/// Port of `system/core/Common.php` global helpers.
pub fn escape_html(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#x27;")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_html_entities() {
        assert_eq!(escape_html("<a>\"'"), "&lt;a&gt;&quot;&#x27;");
        assert_eq!(escape_html("Rust"), "Rust");
    }
}
