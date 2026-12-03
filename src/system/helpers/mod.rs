use super::CiError;
use std::collections::HashMap;
use std::sync::Arc;

pub mod array_helper;
pub mod captcha_helper;
pub mod cookie_helper;
pub mod date_helper;
pub mod directory_helper;
pub mod download_helper;
pub mod email_helper;
pub mod file_helper;
pub mod form_helper;
pub mod html_helper;
pub mod inflector_helper;
pub mod language_helper;
pub mod number_helper;
pub mod path_helper;
pub mod security_helper;
pub mod smiley_helper;
pub mod string_helper;
pub mod text_helper;
pub mod typography_helper;
pub mod url_helper;
pub mod xml_helper;

type Helper = Arc<dyn Fn(&[String]) -> Result<String, CiError> + Send + Sync>;

#[derive(Clone, Default)]
pub struct CiHelpers {
    helpers: HashMap<String, Helper>,
}

impl CiHelpers {
    pub fn register<F>(&mut self, name: impl Into<String>, helper: F)
    where
        F: Fn(&[String]) -> Result<String, CiError> + Send + Sync + 'static,
    {
        self.helpers.insert(name.into(), Arc::new(helper));
    }

    pub fn call(&self, name: &str, args: &[String]) -> Result<String, CiError> {
        self.helpers
            .get(name)
            .ok_or_else(|| CiError::Internal(format!("Helper not found: {name}")))?(args)
    }
}

pub fn register_core_helpers(helpers: &mut CiHelpers, base_url: String) {
    register_core_helpers_with_index(helpers, base_url, String::new());
}

pub fn register_core_helpers_with_index(
    helpers: &mut CiHelpers,
    base_url: String,
    index_page: String,
) {
    url_helper::register(helpers, base_url, index_page);
    form_helper::register(helpers);
    text_helper::register(helpers);
    inflector_helper::register(helpers);
    string_helper::register(helpers);
    number_helper::register(helpers);
    html_helper::register(helpers);
    security_helper::register(helpers);
    xml_helper::register(helpers);
    typography_helper::register(helpers);
}

pub use array_helper::CiArray;
pub use captcha_helper::{CiCaptcha, CiCaptchaResult};
pub use cookie_helper::CiCookie;
pub use date_helper::CiDate;
pub use directory_helper::{CiDirectory, DirectoryEntry};
pub use file_helper::{CiFile, CiFileError, CiFileInfo};
pub use html_helper::CiHtml;
pub use inflector_helper::CiInflector;
pub use language_helper::CiLanguageHelper;
pub use number_helper::CiNumber;
pub use path_helper::CiPath;
pub use security_helper::CiSecurityHelper;
pub use smiley_helper::CiSmiley;
pub use string_helper::CiString;
pub use text_helper::CiText;
pub use typography_helper::CiTypographyHelper;
pub use xml_helper::CiXml;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registers_core_helper_set() {
        let mut helpers = CiHelpers::default();
        register_core_helpers(&mut helpers, "https://example.test/".into());
        assert_eq!(
            helpers
                .call("word_limiter", &["one two three".into(), "2".into()])
                .unwrap(),
            "one two&#8230;"
        );
        assert_eq!(
            helpers.call("humanize", &["user_name".into()]).unwrap(),
            "User name"
        );
        assert_eq!(helpers.call("form_close", &[]).unwrap(), "</form>");
    }
}
