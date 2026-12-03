#[derive(Clone, Debug, Default)]
pub struct CiTypography;

impl CiTypography {
    pub fn new() -> Self {
        Self
    }
    pub fn format_characters(&self, value: &str) -> String {
        value
            .replace("...", "…")
            .replace(" -- ", " — ")
            .replace(" (c) ", " © ")
    }
    pub fn nl2br_except_pre(&self, value: &str) -> String {
        value
            .split("<pre>")
            .enumerate()
            .map(|(index, part)| {
                if index == 0 {
                    part.replace("\r\n", "\n").replace('\n', "<br />\n")
                } else {
                    part.to_owned()
                }
            })
            .collect::<Vec<_>>()
            .join("<pre>")
    }
    pub fn auto_typography(&self, value: &str, reduce_linebreaks: bool) -> String {
        let formatted = self.format_characters(value.trim());
        let normalized = if reduce_linebreaks {
            formatted.replace("\n\n\n", "\n\n")
        } else {
            formatted
        };
        let paragraphs = normalized.split("\n\n").collect::<Vec<_>>();
        paragraphs
            .into_iter()
            .filter(|paragraph| !paragraph.trim().is_empty())
            .map(|paragraph| format!("<p>{}</p>", self.nl2br_except_pre(paragraph.trim())))
            .collect::<Vec<_>>()
            .join("\n")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn formats_text_and_preserves_pre() {
        let typography = CiTypography::new();
        assert_eq!(typography.format_characters("Wait... -- ok"), "Wait… — ok");
        assert_eq!(
            typography.nl2br_except_pre("a\nb<pre>c\nd"),
            "a<br />\nb<pre>c\nd"
        );
        assert!(
            typography
                .auto_typography("hello\n\nworld", false)
                .contains("<p>world</p>")
        );
    }
}
