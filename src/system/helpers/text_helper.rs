use super::CiHelpers;

#[derive(Clone, Debug, Default)]
pub struct CiText;
impl CiText {
    pub fn word_limiter(&self, value: &str, limit: usize, end: &str) -> String {
        let words: Vec<_> = value.split_whitespace().collect();
        if words.len() <= limit {
            value.into()
        } else {
            format!("{}{}", words[..limit].join(" "), end)
        }
    }
    pub fn character_limiter(&self, value: &str, limit: usize, end: &str) -> String {
        let chars: Vec<_> = value.chars().collect();
        if chars.len() <= limit {
            value.into()
        } else {
            format!("{}{}", chars[..limit].iter().collect::<String>(), end)
        }
    }
    pub fn word_censor(&self, value: &str, censored: &[&str], replacement: &str) -> String {
        censored.iter().fold(value.to_owned(), |result, word| {
            result.replace(word, replacement)
        })
    }
    pub fn highlight_phrase(&self, value: &str, phrase: &str, open: &str, close: &str) -> String {
        if phrase.is_empty() {
            value.into()
        } else {
            value.replace(phrase, &format!("{open}{phrase}{close}"))
        }
    }
    pub fn ellipsize(
        &self,
        value: &str,
        max_length: usize,
        position: f32,
        ellipsis: &str,
    ) -> String {
        let chars: Vec<_> = value.chars().collect();
        if chars.len() <= max_length {
            return value.into();
        }
        let budget = max_length.saturating_sub(ellipsis.chars().count());
        let start =
            ((chars.len().saturating_sub(budget)) as f32 * position.clamp(0.0, 1.0)) as usize;
        let end = (start + budget).min(chars.len());
        format!(
            "{}{}{}",
            if start > 0 { ellipsis } else { "" },
            chars[start..end].iter().collect::<String>(),
            if end < chars.len() { ellipsis } else { "" }
        )
    }
}

pub fn register(helpers: &mut CiHelpers) {
    helpers.register("word_limiter", |args| {
        let value = args.first().map(String::as_str).unwrap_or("");
        let limit = args
            .get(1)
            .and_then(|value| value.parse().ok())
            .unwrap_or(100);
        Ok(CiText.word_limiter(
            value,
            limit,
            args.get(2).map(String::as_str).unwrap_or("&#8230;"),
        ))
    });
    helpers.register("character_limiter", |args| {
        let value = args.first().map(String::as_str).unwrap_or("");
        let limit = args
            .get(1)
            .and_then(|value| value.parse().ok())
            .unwrap_or(500);
        Ok(CiText.character_limiter(
            value,
            limit,
            args.get(2).map(String::as_str).unwrap_or("&#8230;"),
        ))
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn limits_censors_and_highlights_text() {
        let text = CiText;
        assert_eq!(text.word_limiter("one two three", 2, "..."), "one two...");
        assert_eq!(text.character_limiter("abcdef", 3, "…"), "abc…");
        assert_eq!(text.word_censor("bad word", &["bad"], "***"), "*** word");
        assert_eq!(
            text.highlight_phrase("rust is fast", "rust", "<b>", "</b>"),
            "<b>rust</b> is fast"
        );
    }
}
