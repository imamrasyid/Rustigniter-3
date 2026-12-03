#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CiConfig {
    pub base_url: String,
    pub index_page: String,
    pub uri_protocol: UriProtocol,
    pub url_suffix: String,
    pub language: String,
    pub charset: String,
    pub cache_path: String,
    pub enable_hooks: bool,
    pub enable_query_strings: bool,
    pub controller_trigger: String,
    pub function_trigger: String,
    pub directory_trigger: String,
    pub translate_uri_dashes: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UriProtocol {
    RequestUri,
    QueryString,
    PathInfo,
}

impl Default for CiConfig {
    fn default() -> Self {
        Self {
            base_url: String::new(),
            index_page: "index.php".into(),
            uri_protocol: UriProtocol::RequestUri,
            url_suffix: String::new(),
            language: "english".into(),
            charset: "UTF-8".into(),
            cache_path: String::new(),
            enable_hooks: false,
            enable_query_strings: false,
            controller_trigger: "c".into(),
            function_trigger: "m".into(),
            directory_trigger: "d".into(),
            translate_uri_dashes: false,
        }
    }
}

impl CiConfig {
    pub fn from_file(path: impl AsRef<std::path::Path>) -> Result<Self, String> {
        let source = std::fs::read_to_string(path).map_err(|error| error.to_string())?;
        Ok(Self::from_php_source(&source))
    }

    pub fn from_php_source(source: &str) -> Self {
        let mut config = Self::default();
        for (key, target) in [
            ("base_url", &mut config.base_url),
            ("index_page", &mut config.index_page),
            ("url_suffix", &mut config.url_suffix),
            ("language", &mut config.language),
            ("charset", &mut config.charset),
            ("cache_path", &mut config.cache_path),
            ("controller_trigger", &mut config.controller_trigger),
            ("function_trigger", &mut config.function_trigger),
            ("directory_trigger", &mut config.directory_trigger),
        ] {
            if let Some(value) = php_config_string(source, key) {
                *target = value;
            }
        }
        if let Some(value) = php_config_string(source, "uri_protocol") {
            config.uri_protocol = match value.to_ascii_uppercase().as_str() {
                "QUERY_STRING" => UriProtocol::QueryString,
                "PATH_INFO" => UriProtocol::PathInfo,
                _ => UriProtocol::RequestUri,
            };
        }
        if let Some(value) = php_config_bool(source, "enable_hooks") {
            config.enable_hooks = value;
        }
        if let Some(value) = php_config_bool(source, "enable_query_strings") {
            config.enable_query_strings = value;
        }
        config
    }

    pub fn from_env() -> Self {
        let mut config = Self::default();
        if let Ok(value) = std::env::var("CI_BASE_URL") {
            config.base_url = value;
        }
        if let Ok(value) = std::env::var("CI_INDEX_PAGE") {
            config.index_page = value;
        }
        if let Ok(value) = std::env::var("CI_LANGUAGE") {
            config.language = value;
        }
        if let Ok(value) = std::env::var("CI_CHARSET") {
            config.charset = value;
        }
        if let Ok(value) = std::env::var("CI_CACHE_PATH") {
            config.cache_path = value;
        }
        if let Ok(value) = std::env::var("CI_URL_SUFFIX") {
            config.url_suffix = value;
        }
        if let Ok(value) = std::env::var("CI_TRANSLATE_URI_DASHES") {
            config.translate_uri_dashes = value == "1" || value.eq_ignore_ascii_case("true");
        }
        if let Ok(value) = std::env::var("CI_ENABLE_HOOKS") {
            config.enable_hooks = value == "1" || value.eq_ignore_ascii_case("true");
        }
        if let Ok(value) = std::env::var("CI_ENABLE_QUERY_STRINGS") {
            config.enable_query_strings = value == "1" || value.eq_ignore_ascii_case("true");
        }
        if let Ok(value) = std::env::var("CI_CONTROLLER_TRIGGER") {
            config.controller_trigger = value;
        }
        if let Ok(value) = std::env::var("CI_FUNCTION_TRIGGER") {
            config.function_trigger = value;
        }
        if let Ok(value) = std::env::var("CI_DIRECTORY_TRIGGER") {
            config.directory_trigger = value;
        }
        config
    }
}

fn php_config_string(source: &str, key: &str) -> Option<String> {
    let marker = format!("['{key}']");
    let start = source.find(&marker)?;
    let value = source[start..].split("=").nth(1)?.trim();
    if !value.starts_with('\'') {
        return None;
    }
    Some(value[1..].split('\'').next()?.to_owned())
}

fn php_config_bool(source: &str, key: &str) -> Option<bool> {
    let marker = format!("['{key}']");
    let start = source.find(&marker)?;
    let value = source[start..].split("=").nth(1)?.trim();
    if value.starts_with("TRUE") || value.starts_with("true") {
        Some(true)
    } else if value.starts_with("FALSE") || value.starts_with("false") {
        Some(false)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_codeigniter_configuration() {
        let config = CiConfig::default();
        assert_eq!(config.index_page, "index.php");
        assert_eq!(config.language, "english");
        assert_eq!(config.charset, "UTF-8");
        assert_eq!(config.uri_protocol, UriProtocol::RequestUri);
    }

    #[test]
    fn parses_ci3_config_php_values() {
        let source = r#"
            $config['base_url'] = 'https://example.test/';
            $config['index_page'] = 'index.php';
            $config['charset'] = 'UTF-8';
            $config['cache_path'] = '/tmp/ci-cache/';
            $config['url_suffix'] = '.html';
            $config['uri_protocol'] = 'PATH_INFO';
            $config['enable_hooks'] = TRUE;
        "#;
        let config = CiConfig::from_php_source(source);
        assert_eq!(config.base_url, "https://example.test/");
        assert_eq!(config.cache_path, "/tmp/ci-cache/");
        assert_eq!(config.url_suffix, ".html");
        assert_eq!(config.uri_protocol, UriProtocol::PathInfo);
        assert!(config.enable_hooks);
    }
}
