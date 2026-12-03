//! Port of `system/helpers/language_helper.php`.

use crate::system::core::common::escape_html;
use crate::system::core::lang::CiLanguage;

pub struct CiLanguageHelper;

impl CiLanguageHelper {
    /// Fetches a language line, optionally wrapping it in `<label for="...">` if `for_attr` is non-empty.
    pub fn lang(language: &CiLanguage, line: &str, for_attr: Option<&str>) -> String {
        let text = language.line(line).unwrap_or(line);
        match for_attr {
            Some(attr) if !attr.is_empty() => {
                format!("<label for=\"{}\">{}</label>", escape_html(attr), text)
            }
            _ => text.to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_language_line_with_optional_label() {
        let lang = CiLanguage::from_php_source("<?php $lang['username'] = 'Username';");
        assert_eq!(CiLanguageHelper::lang(&lang, "username", None), "Username");
        assert_eq!(
            CiLanguageHelper::lang(&lang, "username", Some("user_input")),
            "<label for=\"user_input\">Username</label>"
        );
    }
}
