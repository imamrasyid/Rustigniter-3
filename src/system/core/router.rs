use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RouterConfig {
    pub default_controller: String,
    pub not_found_override: Option<String>,
    pub translate_uri_dashes: bool,
    pub custom_routes: HashMap<String, String>,
    route_order: Vec<(String, String)>,
}

impl Default for RouterConfig {
    fn default() -> Self {
        Self {
            default_controller: "welcome".into(),
            not_found_override: None,
            translate_uri_dashes: false,
            custom_routes: HashMap::new(),
            route_order: Vec::new(),
        }
    }
}

impl RouterConfig {
    pub fn from_file(path: impl AsRef<std::path::Path>) -> Result<Self, String> {
        let source = std::fs::read_to_string(path).map_err(|error| error.to_string())?;
        Ok(Self::from_php_source(&source))
    }

    pub fn from_php_source(source: &str) -> Self {
        let mut config = Self::default();
        if let Some(value) = php_route_string(source, "default_controller") {
            config.default_controller = value;
        }
        if let Some(value) = php_route_string(source, "404_override") {
            config.not_found_override = (!value.is_empty()).then_some(value);
        }
        if let Some(value) = php_route_bool(source, "translate_uri_dashes") {
            config.translate_uri_dashes = value;
        }
        for (path, target) in php_route_mappings(source) {
            config.custom_routes.insert(path.clone(), target.clone());
            config.route_order.push((path, target));
        }
        config
    }

    pub fn from_env() -> Self {
        let mut config = Self::default();
        config.apply_env();
        config
    }

    pub fn from_file_with_env(path: impl AsRef<std::path::Path>) -> Result<Self, String> {
        let mut config = Self::from_file(path)?;
        config.apply_env();
        Ok(config)
    }

    pub fn register_route(&mut self, pattern: impl Into<String>, target: impl Into<String>) {
        let pattern = pattern.into();
        let target = target.into();
        self.custom_routes.insert(pattern.clone(), target.clone());
        self.route_order.push((pattern, target));
    }

    fn apply_env(&mut self) {
        if let Ok(value) = std::env::var("CI_DEFAULT_CONTROLLER") {
            self.default_controller = value;
        }
        if let Ok(value) = std::env::var("CI_404_OVERRIDE") {
            self.not_found_override = (!value.is_empty()).then_some(value);
        }
        if let Ok(value) = std::env::var("CI_TRANSLATE_URI_DASHES") {
            self.translate_uri_dashes = value == "1" || value.eq_ignore_ascii_case("true");
        }
    }
}

fn php_route_string(source: &str, key: &str) -> Option<String> {
    let marker = format!("['{key}']");
    let start = source.find(&marker)?;
    let remainder = &source[start + marker.len()..];
    let value_start = remainder.find('\'')? + 1;
    Some(remainder[value_start..].split('\'').next()?.to_owned())
}

fn php_route_bool(source: &str, key: &str) -> Option<bool> {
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

fn php_route_mappings(source: &str) -> Vec<(String, String)> {
    source
        .lines()
        .filter_map(|line| {
            let start = line.find("$route['")? + 8;
            let key_end = line[start..].find("']")?;
            let key = &line[start..start + key_end];
            if matches!(
                key,
                "default_controller" | "404_override" | "translate_uri_dashes"
            ) {
                return None;
            }
            let value_start = line.find("= '")? + 3;
            let value = line[value_start..].split('\'').next()?.to_owned();
            Some((key.trim_matches('/').to_owned(), value))
        })
        .collect()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RouteMatch {
    pub controller: String,
    pub method: String,
    pub segments: Vec<String>,
}

impl RouterConfig {
    pub fn resolve(&self, path: &str) -> Option<RouteMatch> {
        let normalized_path = path.trim_matches('/');
        if let Some(target) = self.custom_routes.get(normalized_path) {
            return self.resolve_target(target);
        }
        let ordered_routes = if self.route_order.is_empty() {
            self.custom_routes
                .iter()
                .map(|(pattern, target)| (pattern.clone(), target.clone()))
                .collect::<Vec<_>>()
        } else {
            self.route_order.clone()
        };
        for (pattern, target) in ordered_routes {
            if let Some(parameters) = route_parameters(&pattern, normalized_path) {
                let expanded = parameters
                    .iter()
                    .enumerate()
                    .fold(target, |target, (index, value)| {
                        target.replace(&format!("${}", index + 1), value)
                    });
                return self.resolve_target(&expanded);
            }
        }
        let parts: Vec<_> = path
            .trim_matches('/')
            .split('/')
            .filter(|part| !part.is_empty())
            .collect();
        if parts.is_empty() {
            return Some(RouteMatch {
                controller: self.default_controller.clone(),
                method: "index".into(),
                segments: Vec::new(),
            });
        }

        let index_prefix = parts[0] == "index.php";
        let controller_index = if index_prefix { 1 } else { 0 };
        let controller = parts.get(controller_index).map_or_else(
            || self.default_controller.clone(),
            |part| self.normalize(part),
        );
        let method = parts
            .get(controller_index + 1)
            .map_or_else(|| "index".into(), |part| self.normalize(part));
        let segments = parts
            .iter()
            .skip(controller_index + 2)
            .map(|part| (*part).to_owned())
            .collect();

        Some(RouteMatch {
            controller,
            method,
            segments,
        })
    }

    pub fn resolve_query_strings(
        &self,
        path: &str,
        controller: Option<&str>,
        method: Option<&str>,
    ) -> Option<RouteMatch> {
        if controller.is_none() && method.is_none() {
            return self.resolve(path);
        }
        Some(RouteMatch {
            controller: controller
                .filter(|value| !value.is_empty())
                .map(|value| self.normalize(value))
                .unwrap_or_else(|| self.default_controller.clone()),
            method: method
                .filter(|value| !value.is_empty())
                .map(|value| self.normalize(value))
                .unwrap_or_else(|| "index".into()),
            segments: Vec::new(),
        })
    }

    pub fn resolve_target(&self, target: &str) -> Option<RouteMatch> {
        let parts: Vec<_> = target.split('/').filter(|part| !part.is_empty()).collect();
        if parts.is_empty() {
            return None;
        }
        Some(RouteMatch {
            controller: self.normalize(parts[0]),
            method: parts
                .get(1)
                .map_or_else(|| "index".into(), |part| self.normalize(part)),
            segments: parts
                .iter()
                .skip(2)
                .map(|part| (*part).to_owned())
                .collect(),
        })
    }

    fn normalize(&self, value: &str) -> String {
        if self.translate_uri_dashes {
            value.replace('-', "_")
        } else {
            value.to_owned()
        }
    }
}

fn route_parameters(pattern: &str, path: &str) -> Option<Vec<String>> {
    let pattern_parts: Vec<_> = pattern.trim_matches('/').split('/').collect();
    let path_parts: Vec<_> = path.trim_matches('/').split('/').collect();
    let any_tail = pattern_parts.last() == Some(&"(:any)");
    if (!any_tail && pattern_parts.len() != path_parts.len())
        || (any_tail && path_parts.len() < pattern_parts.len() - 1)
    {
        return None;
    }
    let mut parameters = Vec::new();
    for (index, pattern) in pattern_parts.iter().enumerate() {
        if any_tail && index == pattern_parts.len() - 1 {
            parameters.push(path_parts[index..].join("/"));
            break;
        }
        let value = path_parts[index];
        match *pattern {
            "(:any)" => parameters.push(value.to_owned()),
            "(:num)" if value.chars().all(|character| character.is_ascii_digit()) => {
                parameters.push(value.to_owned())
            }
            "(:alpha)"
                if value
                    .chars()
                    .all(|character| character.is_ascii_alphabetic()) =>
            {
                parameters.push(value.to_owned())
            }
            "(:alnum)"
                if value
                    .chars()
                    .all(|character| character.is_ascii_alphanumeric()) =>
            {
                parameters.push(value.to_owned())
            }
            _ if *pattern == value => {}
            _ => return None,
        }
    }
    Some(parameters)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_default_controller() {
        assert_eq!(
            RouterConfig::default().resolve("/"),
            Some(RouteMatch {
                controller: "welcome".into(),
                method: "index".into(),
                segments: vec![],
            })
        );
    }

    #[test]
    fn resolves_controller_method_and_segments() {
        assert_eq!(
            RouterConfig::default().resolve("/users/show/42"),
            Some(RouteMatch {
                controller: "users".into(),
                method: "show".into(),
                segments: vec!["42".into()],
            })
        );
    }

    #[test]
    fn optionally_translates_dashes() {
        let config = RouterConfig {
            translate_uri_dashes: true,
            ..RouterConfig::default()
        };
        assert_eq!(
            config.resolve("/user-admin/list-all").unwrap().controller,
            "user_admin"
        );
        assert_eq!(
            config.resolve("/user-admin/list-all").unwrap().method,
            "list_all"
        );
    }

    #[test]
    fn parses_ci3_routes_configuration() {
        let source = r#"
            $route['default_controller'] = 'dashboard';
            $route['404_override'] = 'errors/not_found';
            $route['translate_uri_dashes'] = TRUE;
            $route['login'] = 'auth/login';
        "#;
        let config = RouterConfig::from_php_source(source);
        assert_eq!(config.default_controller, "dashboard");
        assert_eq!(
            config.not_found_override.as_deref(),
            Some("errors/not_found")
        );
        assert!(config.translate_uri_dashes);
        assert_eq!(
            config.custom_routes.get("login"),
            Some(&"auth/login".to_owned())
        );
        assert_eq!(config.resolve("/login").unwrap().controller, "auth");
        assert_eq!(config.resolve("/login").unwrap().method, "login");
    }

    #[test]
    fn resolves_ci3_wildcard_routes_and_substitutes_parameters() {
        let config = RouterConfig::from_php_source(
            "$route['blog/(:num)'] = 'posts/show/$1';\n$route['files/(:any)'] = 'files/read/$1';",
        );
        let numeric = config.resolve("/blog/42").unwrap();
        assert_eq!(numeric.controller, "posts");
        assert_eq!(numeric.method, "show");
        assert_eq!(numeric.segments, vec!["42"]);
        assert_eq!(config.resolve("/blog/nope").unwrap().controller, "blog");
    }

    #[test]
    fn resolves_query_string_controller_and_method() {
        let config = RouterConfig::default();
        let route = config
            .resolve_query_strings("/", Some("users"), Some("show"))
            .unwrap();
        assert_eq!(route.controller, "users");
        assert_eq!(route.method, "show");
    }

    #[test]
    fn any_wildcard_captures_multiple_path_segments() {
        let config = RouterConfig::from_php_source("$route['files/(:any)'] = 'files/read/$1';");
        let route = config.resolve("/files/a/b/c").unwrap();
        assert_eq!(route.segments, vec!["a", "b", "c"]);
    }

    #[test]
    fn supports_alpha_and_alphanumeric_constraints() {
        let config = RouterConfig::from_php_source(
            "$route['team/(:alpha)'] = 'team/show/$1';\n$route['item/(:alnum)'] = 'item/show/$1';",
        );
        assert_eq!(config.resolve("/team/rust").unwrap().method, "show");
        assert_eq!(config.resolve("/team/rust-1").unwrap().method, "rust-1");
        assert_eq!(config.resolve("/item/rust42").unwrap().method, "show");
    }
}
