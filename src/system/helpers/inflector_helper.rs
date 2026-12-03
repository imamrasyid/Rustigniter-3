use super::CiHelpers;

#[derive(Clone, Debug, Default)]
pub struct CiInflector;
impl CiInflector {
    pub fn plural(&self, word: &str) -> String {
        if word.ends_with('y') && !word.ends_with("ay") && !word.ends_with("ey") {
            format!("{}ies", &word[..word.len() - 1])
        } else if ["s", "x", "ch", "sh"]
            .iter()
            .any(|suffix| word.ends_with(suffix))
        {
            format!("{word}es")
        } else {
            format!("{word}s")
        }
    }
    pub fn singular(&self, word: &str) -> String {
        if let Some(stem) = word.strip_suffix("ies") {
            format!("{stem}y")
        } else if word.ends_with("ses")
            || word.ends_with("xes")
            || word.ends_with("ches")
            || word.ends_with("shes")
        {
            word[..word.len() - 2].into()
        } else if let Some(stem) = word.strip_suffix('s') {
            stem.into()
        } else {
            word.into()
        }
    }
    pub fn camelize(&self, value: &str) -> String {
        value
            .split(['_', '-'])
            .filter(|part| !part.is_empty())
            .map(|part| {
                let mut chars = part.chars();
                chars
                    .next()
                    .map(|c| c.to_uppercase().collect::<String>() + chars.as_str())
                    .unwrap_or_default()
            })
            .collect()
    }
    pub fn underscore(&self, value: &str) -> String {
        value
            .chars()
            .enumerate()
            .map(|(index, c)| {
                if c.is_uppercase() && index > 0 {
                    format!("_{}", c.to_ascii_lowercase())
                } else {
                    c.to_ascii_lowercase().to_string()
                }
            })
            .collect()
    }
    pub fn humanize(&self, value: &str, separator: char) -> String {
        let mut result = value
            .replace('_', &separator.to_string())
            .replace('-', &separator.to_string());
        if let Some(first) = result.get_mut(0..1) {
            first.make_ascii_uppercase();
        }
        result
    }
}
pub fn register(helpers: &mut CiHelpers) {
    helpers.register("humanize", |args| {
        Ok(CiInflector.humanize(args.first().map(String::as_str).unwrap_or(""), ' '))
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn transforms_common_names() {
        let i = CiInflector;
        assert_eq!(i.plural("city"), "cities");
        assert_eq!(i.singular("boxes"), "box");
        assert_eq!(i.camelize("user_profile"), "UserProfile");
        assert_eq!(i.underscore("UserProfile"), "user_profile");
        assert_eq!(i.humanize("user_name", ' '), "User name");
    }
}
