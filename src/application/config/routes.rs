//! Port of `application/config/routes.php`.

use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CiRoutesConfig {
    pub default_controller: String,
    pub _404_override: String,
    pub translate_uri_dashes: bool,
    pub routes: HashMap<String, String>,
}

impl Default for CiRoutesConfig {
    fn default() -> Self {
        Self {
            default_controller: "welcome".into(),
            _404_override: String::new(),
            translate_uri_dashes: false,
            routes: HashMap::new(),
        }
    }
}
