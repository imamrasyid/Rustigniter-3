//! Port of `system/helpers/captcha_helper.php`.

use crate::system::helpers::string_helper::CiString;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CiCaptchaResult {
    pub word: String,
    pub time: i64,
    pub image: String,
}

pub struct CiCaptcha;

impl CiCaptcha {
    /// Generates a lightweight SVG-based CAPTCHA payload without requiring GD/TTF runtime.
    pub fn create_captcha(
        word: Option<&str>,
        word_length: usize,
        width: u32,
        height: u32,
    ) -> CiCaptchaResult {
        let word = word
            .filter(|w| !w.is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| CiString::random_string("alnum", word_length.max(4)));
        let time = chrono::Utc::now().timestamp();
        let image = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{height}\"><text x=\"10\" y=\"{}\">{word}</text></svg>",
            height / 2 + 5
        );
        CiCaptchaResult { word, time, image }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_captcha_with_word_and_svg() {
        let cap = CiCaptcha::create_captcha(Some("AB12"), 4, 150, 30);
        assert_eq!(cap.word, "AB12");
        assert!(cap.image.contains("AB12"));
    }
}
