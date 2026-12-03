use super::CiHelpers;
use crate::system::core::common::escape_html;

pub fn base_url(base_url: &str, suffix: &str) -> String {
    format!("{base_url}{}", suffix.trim_start_matches('/'))
}

pub fn site_url(base_url: &str, index_page: &str, suffix: &str) -> String {
    let index = if index_page.is_empty() {
        String::new()
    } else {
        format!("{}/", index_page.trim_matches('/'))
    };
    format!("{base_url}{index}{}", suffix.trim_start_matches('/'))
}

pub fn url_title(value: &str, separator: &str) -> String {
    let mut title = String::new();
    let mut pending_separator = false;
    for character in value.chars() {
        if character.is_alphanumeric() {
            if pending_separator && !title.is_empty() {
                title.push_str(separator);
            }
            title.extend(character.to_lowercase());
            pending_separator = false;
        } else {
            pending_separator = true;
        }
    }
    title
}

pub fn anchor(uri: &str, title: &str) -> String {
    format!(
        "<a href=\"{}\">{}</a>",
        escape_html(uri),
        escape_html(title)
    )
}

pub fn register(helpers: &mut CiHelpers, base_url_value: String, index_page: String) {
    let site_base_url = base_url_value.clone();
    helpers.register("base_url", move |args| {
        let suffix = args.first().map(String::as_str).unwrap_or("");
        Ok(base_url(&base_url_value, suffix))
    });

    helpers.register("site_url", move |args| {
        let suffix = args.first().map(String::as_str).unwrap_or("");
        Ok(site_url(&site_base_url, &index_page, suffix))
    });

    helpers.register("url_title", |args| {
        let value = args.first().map(String::as_str).unwrap_or("");
        let separator = args.get(1).map(String::as_str).unwrap_or("-");
        Ok(url_title(value, separator))
    });

    helpers.register("anchor", |args| {
        let uri = args.first().map(String::as_str).unwrap_or("");
        let title = args.get(1).map(String::as_str).unwrap_or(uri);
        Ok(anchor(uri, title))
    });

    helpers.register("html_escape", |args| {
        Ok(escape_html(args.first().map(String::as_str).unwrap_or("")))
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn registry() -> CiHelpers {
        let mut helpers = CiHelpers::default();
        register(&mut helpers, "https://example.test/".into(), String::new());
        helpers
    }

    #[test]
    fn builds_urls() {
        let helpers = registry();
        assert_eq!(
            helpers.call("base_url", &["users".into()]).unwrap(),
            "https://example.test/users"
        );
        assert_eq!(
            helpers.call("site_url", &["/welcome".into()]).unwrap(),
            "https://example.test/welcome"
        );
        assert_eq!(url_title("Hello, Rust World!", "-"), "hello-rust-world");
    }

    #[test]
    fn site_url_includes_configured_index_page() {
        let mut helpers = CiHelpers::default();
        register(
            &mut helpers,
            "https://example.test/".into(),
            "index.php".into(),
        );
        assert_eq!(
            helpers.call("site_url", &["welcome".into()]).unwrap(),
            "https://example.test/index.php/welcome"
        );
    }

    #[test]
    fn escapes_attributes_and_titles() {
        let helpers = registry();
        assert_eq!(
            helpers
                .call("anchor", &["/docs?a=1&b=2".into(), "Docs & API".into()])
                .unwrap(),
            "<a href=\"/docs?a=1&amp;b=2\">Docs &amp; API</a>"
        );
        assert_eq!(
            helpers.call("html_escape", &["<a>\"".into()]).unwrap(),
            "&lt;a&gt;&quot;"
        );
        assert_eq!(
            helpers
                .call("url_title", &["Hello, Rust World!".into()])
                .unwrap(),
            "hello-rust-world"
        );
    }

    #[test]
    fn missing_helper_is_an_error() {
        let error = CiHelpers::default().call("missing", &[]).unwrap_err();
        assert_eq!(
            error,
            crate::system::CiError::Internal("Helper not found: missing".into())
        );
        assert_eq!(error.to_string(), "Helper not found: missing");
    }
}
