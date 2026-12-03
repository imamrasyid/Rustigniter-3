use std::collections::HashMap;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CiValidation {
    errors: HashMap<String, String>,
}

impl CiValidation {
    pub fn validate(&mut self, field: &str, value: &str, rules: &str) -> bool {
        for rule in rules.split('|').filter(|rule| !rule.is_empty()) {
            let (name, argument) = rule
                .split_once('[')
                .map(|(name, argument)| (name, argument.trim_end_matches(']')))
                .unwrap_or((rule, ""));
            let valid = match name {
                "required" => !value.trim().is_empty(),
                "min_length" => argument
                    .parse::<usize>()
                    .is_ok_and(|min| value.chars().count() >= min),
                "max_length" => argument
                    .parse::<usize>()
                    .is_ok_and(|max| value.chars().count() <= max),
                "integer" => value.parse::<i64>().is_ok(),
                "valid_email" => {
                    let mut parts = value.split('@');
                    parts.next().is_some_and(|local| !local.is_empty())
                        && parts.next().is_some_and(|domain| domain.contains('.'))
                        && parts.next().is_none()
                }
                _ => true,
            };
            if !valid {
                self.errors
                    .entry(field.to_owned())
                    .or_insert_with(|| format!("The {field} field failed the {name} rule."));
                return false;
            }
        }
        self.errors.remove(field);
        true
    }

    pub fn error(&self, field: &str) -> Option<&str> {
        self.errors.get(field).map(String::as_str)
    }

    pub fn set_error(&mut self, field: impl Into<String>, message: impl Into<String>) {
        self.errors.insert(field.into(), message.into());
    }

    pub fn clear_error(&mut self, field: &str) {
        self.errors.remove(field);
    }

    pub fn errors(&self) -> &HashMap<String, String> {
        &self.errors
    }

    pub fn is_valid(&self) -> bool {
        self.errors.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_common_ci3_rules() {
        let mut validation = CiValidation::default();
        assert!(validation.validate("email", "user@example.test", "required|valid_email"));
        assert!(!validation.validate("age", "abc", "required|integer"));
        assert!(validation.error("age").is_some());
        assert!(!validation.is_valid());
        assert!(validation.validate("age", "42", "required|integer"));
        assert!(validation.is_valid());
    }

    #[test]
    fn supports_custom_and_cleared_messages() {
        let mut validation = CiValidation::default();
        validation.set_error("name", "Name is required.");
        assert_eq!(validation.error("name"), Some("Name is required."));
        validation.clear_error("name");
        assert!(validation.is_valid());
    }
}
