//! Port of `system/helpers/smiley_helper.php`.

use std::collections::HashMap;

pub struct CiSmiley;

impl CiSmiley {
    /// Replaces smiley tokens in `input` with `<img>` tags pointing to `image_url`.
    pub fn parse_smileys(
        input: &str,
        image_url: &str,
        smileys: &HashMap<String, (String, String, String, String)>,
    ) -> String {
        let base = image_url.trim_end_matches('/');
        let mut out = input.to_string();
        for (token, (filename, width, height, alt)) in smileys {
            let img = format!(
                "<img src=\"{base}/{filename}\" width=\"{width}\" height=\"{height}\" alt=\"{alt}\" style=\"border:0;\" />"
            );
            out = out.replace(token, &img);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replaces_smiley_tokens() {
        let mut smileys = HashMap::new();
        smileys.insert(
            ":-)".into(),
            ("smile.gif".into(), "19".into(), "19".into(), "smile".into()),
        );
        let rendered =
            CiSmiley::parse_smileys("Hello :-)!", "https://example.com/smileys/", &smileys);
        assert!(rendered.contains("https://example.com/smileys/smile.gif"));
    }
}
