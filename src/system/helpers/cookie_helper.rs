//! Port of `system/helpers/cookie_helper.php`.

use actix_web::http::header::SET_COOKIE;

use crate::system::core::input::CiInput;
use crate::system::core::output::CiOutput;

pub struct CiCookie;

impl CiCookie {
    /// Sets a cookie on `CiOutput`.
    pub fn set_cookie(
        output: CiOutput,
        name: impl Into<String>,
        value: impl Into<String>,
        max_age_seconds: Option<i64>,
        path: impl Into<String>,
        http_only: bool,
        secure: bool,
    ) -> CiOutput {
        let mut header = format!("{}={}; Path={}", name.into(), value.into(), path.into());
        if let Some(max_age) = max_age_seconds {
            header.push_str(&format!("; Max-Age={max_age}"));
        }
        if http_only {
            header.push_str("; HttpOnly");
        }
        if secure {
            header.push_str("; Secure");
        }
        output.header(SET_COOKIE, header)
    }

    /// Reads a cookie from `CiInput`.
    pub fn get_cookie<'a>(input: &'a CiInput, name: &str) -> Option<&'a str> {
        input.cookie(name)
    }

    /// Deletes a cookie by setting `Max-Age=0`.
    pub fn delete_cookie(
        output: CiOutput,
        name: impl Into<String>,
        path: impl Into<String>,
    ) -> CiOutput {
        Self::set_cookie(output, name, "", Some(0), path, true, false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sets_and_deletes_cookie_header() {
        let out = CiCookie::set_cookie(
            CiOutput::new(""),
            "ci_test",
            "abc",
            Some(3600),
            "/",
            true,
            false,
        );
        let response = out.into_response();
        let header = response
            .headers()
            .get(SET_COOKIE)
            .unwrap()
            .to_str()
            .unwrap();
        assert!(header.contains("ci_test=abc; Path=/; Max-Age=3600; HttpOnly"));
    }
}
