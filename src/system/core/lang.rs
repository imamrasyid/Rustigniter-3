use std::collections::HashMap;

#[derive(Clone, Debug, Default)]
pub struct CiLanguage {
    values: HashMap<String, String>,
}

impl CiLanguage {
    pub fn from_php_source(source: &str) -> Self {
        let mut language = Self::default();
        for line in source.lines() {
            let Some(start) = line.find("$lang['") else {
                continue;
            };
            let key_start = start + 7;
            let Some(key_end) = line[key_start..].find("']") else {
                continue;
            };
            let key = &line[key_start..key_start + key_end];
            let Some(value_start) = line[key_start + key_end..].find('=') else {
                continue;
            };
            let value = line[key_start + key_end + value_start + 1..]
                .trim()
                .trim_end_matches(';')
                .trim()
                .trim_matches(['\'', '"'])
                .replace("\\'", "'")
                .replace("\\\"", "\"");
            language.values.insert(key.to_owned(), value);
        }
        language
    }

    pub fn load_file(&mut self, path: impl AsRef<std::path::Path>) -> Result<(), String> {
        let source = std::fs::read_to_string(path).map_err(|error| error.to_string())?;
        self.values.extend(Self::from_php_source(&source).values);
        Ok(())
    }

    pub fn line(&self, key: &str) -> Option<&str> {
        self.values.get(key).map(String::as_str)
    }

    pub fn get(&self, key: &str) -> String {
        self.line(key).unwrap_or(key).to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_ci3_language_lines() {
        let language = CiLanguage::from_php_source(
            "$lang['welcome'] = 'Welcome';\n$lang['quoted'] = \"It\\\'s fine\";",
        );
        assert_eq!(language.line("welcome"), Some("Welcome"));
        assert_eq!(language.get("missing"), "missing");
    }

    #[test]
    fn loads_calendar_language_lines_from_php_source() {
        let language = CiLanguage::from_php_source(
            "<?php\n$lang['cal_su'] = 'Su';\n$lang['cal_sun'] = 'Sun';\n",
        );
        assert_eq!(language.line("cal_su"), Some("Su"));
        assert_eq!(language.line("cal_sun"), Some("Sun"));
    }
}
