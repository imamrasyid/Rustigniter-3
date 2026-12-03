//! Port of `system/helpers/xml_helper.php`.

use super::CiHelpers;

pub struct CiXml;

impl CiXml {
    /// Converts reserved XML characters (`&`, `<`, `>`, `"`, `'`, `-`) to entities.
    pub fn xml_convert(input: &str, protect_all: bool) -> String {
        let _ = protect_all;
        let mut out = String::with_capacity(input.len());
        for ch in input.chars() {
            match ch {
                '&' => out.push_str("&amp;"),
                '<' => out.push_str("&lt;"),
                '>' => out.push_str("&gt;"),
                '"' => out.push_str("&quot;"),
                '\'' => out.push_str("&apos;"),
                '-' => out.push_str("&#45;"),
                _ => out.push(ch),
            }
        }
        out
    }
}

pub fn register(helpers: &mut CiHelpers) {
    helpers.register("xml_convert", |args| {
        let input = args.first().map(String::as_str).unwrap_or("");
        Ok(CiXml::xml_convert(input, false))
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_reserved_xml_chars() {
        assert_eq!(
            CiXml::xml_convert("<tag attr=\"a&b\">'test'-1</tag>", false),
            "&lt;tag attr=&quot;a&amp;b&quot;&gt;&apos;test&apos;&#45;1&lt;/tag&gt;"
        );
    }
}
