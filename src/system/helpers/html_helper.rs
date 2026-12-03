//! Port of `system/helpers/html_helper.php`.

use super::CiHelpers;
use crate::system::core::common::escape_html;

pub struct CiHtml;

impl CiHtml {
    /// Generates an HTML heading tag (`<h1>`..`<h6>`).
    pub fn heading(data: &str, h: u8, attributes: &str) -> String {
        let level = h.clamp(1, 6);
        let attrs = if attributes.trim().is_empty() {
            String::new()
        } else {
            format!(" {}", attributes.trim())
        };
        format!("<h{level}{attrs}>{}</h{level}>", escape_html(data))
    }

    /// Generates `<br />` repeated `count` times.
    pub fn br(count: usize) -> String {
        "<br />".repeat(count)
    }

    /// Generates `&nbsp;` repeated `count` times.
    pub fn nbs(count: usize) -> String {
        "&nbsp;".repeat(count)
    }

    /// Generates an HTML unordered list `<ul>` from `items`.
    pub fn ul(items: &[&str], attributes: &str) -> String {
        Self::list("ul", items, attributes)
    }

    /// Generates an HTML ordered list `<ol>` from `items`.
    pub fn ol(items: &[&str], attributes: &str) -> String {
        Self::list("ol", items, attributes)
    }

    fn list(tag: &str, items: &[&str], attributes: &str) -> String {
        let attrs = if attributes.trim().is_empty() {
            String::new()
        } else {
            format!(" {}", attributes.trim())
        };
        let mut out = format!("<{tag}{attrs}>\n");
        for item in items {
            out.push_str(&format!("<li>{}</li>\n", escape_html(item)));
        }
        out.push_str(&format!("</{tag}>\n"));
        out
    }

    /// Generates a `<meta>` tag.
    pub fn meta(name: &str, content: &str, kind: &str) -> String {
        let attr = if kind == "equiv" {
            "http-equiv"
        } else {
            "name"
        };
        format!(
            "<meta {attr}=\"{}\" content=\"{}\" />\n",
            escape_html(name),
            escape_html(content)
        )
    }

    /// Returns a standard HTML doctype string.
    pub fn doctype(kind: &str) -> &'static str {
        match kind {
            "html5" => "<!DOCTYPE html>",
            "xhtml11" => {
                "<!DOCTYPE html PUBLIC \"-//W3C//DTD XHTML 1.1//EN\" \"http://www.w3.org/TR/xhtml11/DTD/xhtml11.dtd\">"
            }
            "xhtml1-strict" => {
                "<!DOCTYPE html PUBLIC \"-//W3C//DTD XHTML 1.0 Strict//EN\" \"http://www.w3.org/TR/xhtml1/DTD/xhtml1-strict.dtd\">"
            }
            "xhtml1-trans" => {
                "<!DOCTYPE html PUBLIC \"-//W3C//DTD XHTML 1.0 Transitional//EN\" \"http://www.w3.org/TR/xhtml1/DTD/xhtml1-transitional.dtd\">"
            }
            "html4-strict" => {
                "<!DOCTYPE HTML PUBLIC \"-//W3C//DTD HTML 4.01//EN\" \"http://www.w3.org/TR/html4/strict.dtd\">"
            }
            _ => "<!DOCTYPE html>",
        }
    }
}

pub fn register(helpers: &mut CiHelpers) {
    helpers.register("heading", |args| {
        let data = args.first().map(String::as_str).unwrap_or("");
        let h = args.get(1).and_then(|s| s.parse::<u8>().ok()).unwrap_or(1);
        let attrs = args.get(2).map(String::as_str).unwrap_or("");
        Ok(CiHtml::heading(data, h, attrs))
    });
    helpers.register("br", |args| {
        let count = args
            .first()
            .and_then(|s| s.parse::<usize>().ok())
            .unwrap_or(1);
        Ok(CiHtml::br(count))
    });
    helpers.register("nbs", |args| {
        let count = args
            .first()
            .and_then(|s| s.parse::<usize>().ok())
            .unwrap_or(1);
        Ok(CiHtml::nbs(count))
    });
    helpers.register("doctype", |args| {
        let kind = args.first().map(String::as_str).unwrap_or("html5");
        Ok(CiHtml::doctype(kind).to_string())
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn html_helpers_render_escaped_tags() {
        assert_eq!(
            CiHtml::heading("Welcome!", 3, "class=\"pink\""),
            "<h3 class=\"pink\">Welcome!</h3>"
        );
        assert_eq!(CiHtml::br(2), "<br /><br />");
        assert_eq!(CiHtml::nbs(2), "&nbsp;&nbsp;");
        assert_eq!(CiHtml::doctype("html5"), "<!DOCTYPE html>");
        assert_eq!(
            CiHtml::meta("description", "My & Site", "name"),
            "<meta name=\"description\" content=\"My &amp; Site\" />\n"
        );
        assert_eq!(
            CiHtml::ul(&["one", "two"], ""),
            "<ul>\n<li>one</li>\n<li>two</li>\n</ul>\n"
        );
    }
}
