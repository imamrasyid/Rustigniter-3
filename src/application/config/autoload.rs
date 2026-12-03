#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CiAutoloadConfig {
    pub packages: Vec<String>,
    pub libraries: Vec<String>,
    pub drivers: Vec<String>,
    pub helpers: Vec<String>,
    pub config: Vec<String>,
    pub language: Vec<String>,
    pub models: Vec<String>,
}

impl CiAutoloadConfig {
    pub fn from_file(path: impl AsRef<std::path::Path>) -> Result<Self, String> {
        let source = std::fs::read_to_string(path).map_err(|error| error.to_string())?;
        Ok(Self::from_php_source(&source))
    }

    pub fn from_php_source(source: &str) -> Self {
        let mut config = Self::default();
        for (key, target) in [
            ("packages", &mut config.packages),
            ("libraries", &mut config.libraries),
            ("drivers", &mut config.drivers),
            ("helper", &mut config.helpers),
            ("config", &mut config.config),
            ("language", &mut config.language),
            ("model", &mut config.models),
        ] {
            *target = php_array_values(source, key);
        }
        config
    }

    pub fn is_empty(&self) -> bool {
        self.packages.is_empty()
            && self.libraries.is_empty()
            && self.drivers.is_empty()
            && self.helpers.is_empty()
            && self.config.is_empty()
            && self.language.is_empty()
            && self.models.is_empty()
    }
}

fn php_array_values(source: &str, key: &str) -> Vec<String> {
    let marker = format!("$autoload['{key}']");
    let Some(start) = source.find(&marker) else {
        return Vec::new();
    };
    let remainder = &source[start..];
    let Some(array_start) = remainder.find("array(") else {
        return Vec::new();
    };
    let body = &remainder[array_start + 6..];
    let Some(end) = body.find(')') else {
        return Vec::new();
    };
    body[..end]
        .split(',')
        .filter_map(|entry| {
            let value = entry.trim().trim_matches(['\'', '"']);
            (!value.is_empty()).then_some(value.to_owned())
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_ci3_autoload_arrays() {
        let source = "$autoload['libraries'] = array('database', 'session');\n$autoload['helper'] = array('url', 'form');";
        let config = CiAutoloadConfig::from_php_source(source);
        assert_eq!(config.libraries, vec!["database", "session"]);
        assert_eq!(config.helpers, vec!["url", "form"]);
    }

    #[test]
    fn parses_double_quoted_values_and_empty_defaults() {
        let config = CiAutoloadConfig::from_php_source(
            "$autoload['model'] = array(\"users_model\");\n$autoload['helper'] = array();",
        );
        assert_eq!(config.models, vec!["users_model"]);
        assert!(config.helpers.is_empty());
        assert!(!config.is_empty());
    }
}
