//! Port of `application/config/config.php`.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CiAppConfig {
    pub base_url: String,
    pub index_page: String,
    pub uri_protocol: String,
    pub url_suffix: String,
    pub language: String,
    pub charset: String,
    pub enable_hooks: bool,
    pub subclass_prefix: String,
    pub composer_autoload: bool,
    pub permitted_uri_chars: String,
    pub allow_get_array: bool,
    pub enable_query_strings: bool,
    pub controller_trigger: String,
    pub function_trigger: String,
    pub directory_trigger: String,
    pub log_threshold: i32,
    pub log_path: String,
    pub log_file_extension: String,
    pub log_file_permissions: u32,
    pub log_date_format: String,
    pub error_views_path: String,
    pub cache_path: String,
    pub cache_query_string: bool,
    pub encryption_key: String,
    pub sess_driver: String,
    pub sess_cookie_name: String,
    pub sess_expiration: i32,
    pub sess_match_ip: bool,
    pub sess_time_to_update: i32,
    pub sess_regenerate_destroy: bool,
    pub cookie_prefix: String,
    pub cookie_domain: String,
    pub cookie_path: String,
    pub cookie_secure: bool,
    pub cookie_httponly: bool,
    pub cookie_samesite: String,
    pub standardize_newlines: bool,
    pub global_xss_filtering: bool,
    pub csrf_protection: bool,
    pub csrf_token_name: String,
    pub csrf_cookie_name: String,
    pub csrf_expire: i32,
    pub csrf_regenerate: bool,
    pub compress_output: bool,
    pub time_reference: String,
    pub rewrite_short_php_tags: bool,
    pub proxy_ips: String,
}

impl Default for CiAppConfig {
    fn default() -> Self {
        Self {
            base_url: String::new(),
            index_page: "index.php".into(),
            uri_protocol: "REQUEST_URI".into(),
            url_suffix: String::new(),
            language: "english".into(),
            charset: "UTF-8".into(),
            enable_hooks: false,
            subclass_prefix: "MY_".into(),
            composer_autoload: false,
            permitted_uri_chars: "a-z 0-9~%.:_-".into(),
            allow_get_array: true,
            enable_query_strings: false,
            controller_trigger: "c".into(),
            function_trigger: "m".into(),
            directory_trigger: "d".into(),
            log_threshold: 0,
            log_path: String::new(),
            log_file_extension: ".php".into(),
            log_file_permissions: 0o644,
            log_date_format: "Y-m-d H:i:s".into(),
            error_views_path: String::new(),
            cache_path: String::new(),
            cache_query_string: false,
            encryption_key: String::new(),
            sess_driver: "files".into(),
            sess_cookie_name: "ci_session".into(),
            sess_expiration: 7200,
            sess_match_ip: false,
            sess_time_to_update: 300,
            sess_regenerate_destroy: false,
            cookie_prefix: String::new(),
            cookie_domain: String::new(),
            cookie_path: "/".into(),
            cookie_secure: false,
            cookie_httponly: false,
            cookie_samesite: "Lax".into(),
            standardize_newlines: false,
            global_xss_filtering: false,
            csrf_protection: false,
            csrf_token_name: "csrf_test_name".into(),
            csrf_cookie_name: "csrf_cookie_name".into(),
            csrf_expire: 7200,
            csrf_regenerate: true,
            compress_output: false,
            time_reference: "local".into(),
            rewrite_short_php_tags: false,
            proxy_ips: String::new(),
        }
    }
}

impl CiAppConfig {
    pub fn from_php_source(source: &str) -> Self {
        let mut config = Self::default();

        for line in source.lines() {
            let trimmed = line.trim();
            if !trimmed.starts_with("$config['") {
                continue;
            }
            let after_prefix = &trimmed["$config['".len()..];
            let Some((key, rest)) = after_prefix.split_once("'] = ") else {
                continue;
            };
            let Some((raw_value, _)) = rest.split_once(';') else {
                continue;
            };
            let value = raw_value.trim();
            let unquoted = value.trim_matches('\'').trim_matches('"');

            match key {
                "base_url" => config.base_url = unquoted.to_string(),
                "index_page" => config.index_page = unquoted.to_string(),
                "uri_protocol" => config.uri_protocol = unquoted.to_string(),
                "url_suffix" => config.url_suffix = unquoted.to_string(),
                "language" => config.language = unquoted.to_string(),
                "charset" => config.charset = unquoted.to_string(),
                "enable_hooks" => config.enable_hooks = unquoted.eq_ignore_ascii_case("true"),
                "subclass_prefix" => config.subclass_prefix = unquoted.to_string(),
                "composer_autoload" => {
                    config.composer_autoload = unquoted.eq_ignore_ascii_case("true")
                }
                "permitted_uri_chars" => config.permitted_uri_chars = unquoted.to_string(),
                "allow_get_array" => config.allow_get_array = unquoted.eq_ignore_ascii_case("true"),
                "enable_query_strings" => {
                    config.enable_query_strings = unquoted.eq_ignore_ascii_case("true")
                }
                "controller_trigger" => config.controller_trigger = unquoted.to_string(),
                "function_trigger" => config.function_trigger = unquoted.to_string(),
                "directory_trigger" => config.directory_trigger = unquoted.to_string(),
                "log_threshold" => {
                    if let Ok(v) = unquoted.parse() {
                        config.log_threshold = v;
                    }
                }
                "log_path" => config.log_path = unquoted.to_string(),
                "log_file_extension" => config.log_file_extension = unquoted.to_string(),
                "log_file_permissions" => {
                    let octal = unquoted
                        .strip_prefix("0o")
                        .or_else(|| unquoted.strip_prefix('0'))
                        .unwrap_or(unquoted);
                    if let Ok(v) = u32::from_str_radix(octal, 8) {
                        config.log_file_permissions = v;
                    }
                }
                "log_date_format" => config.log_date_format = unquoted.to_string(),
                "error_views_path" => config.error_views_path = unquoted.to_string(),
                "cache_path" => config.cache_path = unquoted.to_string(),
                "cache_query_string" => {
                    config.cache_query_string = unquoted.eq_ignore_ascii_case("true")
                }
                "encryption_key" => config.encryption_key = unquoted.to_string(),
                "sess_driver" => config.sess_driver = unquoted.to_string(),
                "sess_cookie_name" => config.sess_cookie_name = unquoted.to_string(),
                "sess_expiration" => {
                    if let Ok(v) = unquoted.parse() {
                        config.sess_expiration = v;
                    }
                }
                "sess_match_ip" => config.sess_match_ip = unquoted.eq_ignore_ascii_case("true"),
                "sess_time_to_update" => {
                    if let Ok(v) = unquoted.parse() {
                        config.sess_time_to_update = v;
                    }
                }
                "sess_regenerate_destroy" => {
                    config.sess_regenerate_destroy = unquoted.eq_ignore_ascii_case("true")
                }
                "cookie_prefix" => config.cookie_prefix = unquoted.to_string(),
                "cookie_domain" => config.cookie_domain = unquoted.to_string(),
                "cookie_path" => config.cookie_path = unquoted.to_string(),
                "cookie_secure" => config.cookie_secure = unquoted.eq_ignore_ascii_case("true"),
                "cookie_httponly" => config.cookie_httponly = unquoted.eq_ignore_ascii_case("true"),
                "cookie_samesite" => config.cookie_samesite = unquoted.to_string(),
                "standardize_newlines" => {
                    config.standardize_newlines = unquoted.eq_ignore_ascii_case("true")
                }
                "global_xss_filtering" => {
                    config.global_xss_filtering = unquoted.eq_ignore_ascii_case("true")
                }
                "csrf_protection" => config.csrf_protection = unquoted.eq_ignore_ascii_case("true"),
                "csrf_token_name" => config.csrf_token_name = unquoted.to_string(),
                "csrf_cookie_name" => config.csrf_cookie_name = unquoted.to_string(),
                "csrf_expire" => {
                    if let Ok(v) = unquoted.parse() {
                        config.csrf_expire = v;
                    }
                }
                "csrf_regenerate" => config.csrf_regenerate = unquoted.eq_ignore_ascii_case("true"),
                "compress_output" => config.compress_output = unquoted.eq_ignore_ascii_case("true"),
                "time_reference" => config.time_reference = unquoted.to_string(),
                "rewrite_short_php_tags" => {
                    config.rewrite_short_php_tags = unquoted.eq_ignore_ascii_case("true")
                }
                "proxy_ips" => config.proxy_ips = unquoted.to_string(),
                _ => {}
            }
        }

        config
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_ci3_config() {
        let config = CiAppConfig::default();
        assert_eq!(config.base_url, "");
        assert_eq!(config.index_page, "index.php");
        assert_eq!(config.uri_protocol, "REQUEST_URI");
        assert_eq!(config.charset, "UTF-8");
        assert_eq!(config.sess_driver, "files");
        assert_eq!(config.sess_cookie_name, "ci_session");
    }

    #[test]
    fn parses_ci3_config_array() {
        let source = r#"
            $config['base_url'] = 'https://example.com';
            $config['index_page'] = 'index.php';
            $config['uri_protocol'] = 'REQUEST_URI';
            $config['charset'] = 'UTF-8';
            $config['enable_hooks'] = TRUE;
            $config['log_threshold'] = 4;
            $config['sess_driver'] = 'database';
            $config['csrf_protection'] = FALSE;
        "#;
        let config = CiAppConfig::from_php_source(source);
        assert_eq!(config.base_url, "https://example.com");
        assert_eq!(config.charset, "UTF-8");
        assert!(config.enable_hooks);
        assert_eq!(config.log_threshold, 4);
        assert_eq!(config.sess_driver, "database");
        assert!(!config.csrf_protection);
    }

    #[test]
    fn keeps_defaults_for_missing_keys() {
        let config = CiAppConfig::from_php_source("$config['base_url'] = '/';");
        assert_eq!(config.base_url, "/");
        assert_eq!(config.index_page, "index.php");
        assert_eq!(config.sess_driver, "files");
    }

    #[test]
    fn parses_inline_comments_octal_permissions_and_remaining_fields() {
        let source = r#"
            $config['enable_query_strings'] = TRUE; // enable query string routing
            $config['log_file_permissions'] = 0640;
            $config['sess_expiration'] = 3600;
            $config['cookie_secure'] = TRUE;
            $config['csrf_expire'] = 1800;
        "#;
        let config = CiAppConfig::from_php_source(source);
        assert!(config.enable_query_strings);
        assert_eq!(config.log_file_permissions, 0o640);
        assert_eq!(config.sess_expiration, 3600);
        assert!(config.cookie_secure);
        assert_eq!(config.csrf_expire, 1800);
    }
}
