use crate::system::CiUserAgent;
use actix_web::{HttpRequest, http::Method};
use serde::de::DeserializeOwned;
use std::collections::HashMap;

#[derive(Clone, Debug)]
pub struct CiInput {
    method: Method,
    path: String,
    query: HashMap<String, String>,
    headers: HashMap<String, String>,
    cookies: HashMap<String, String>,
    body: Vec<u8>,
}

impl CiInput {
    pub fn from_request(request: &HttpRequest) -> Self {
        let query = url::form_urlencoded::parse(request.query_string().as_bytes())
            .into_owned()
            .collect();
        let headers = request
            .headers()
            .iter()
            .filter_map(|(name, value)| {
                Some((
                    name.as_str().to_ascii_lowercase(),
                    value.to_str().ok()?.to_owned(),
                ))
            })
            .collect();
        let cookies = request
            .cookies()
            .map(|cookies| {
                cookies
                    .iter()
                    .map(|cookie| (cookie.name().to_owned(), cookie.value().to_owned()))
                    .collect()
            })
            .unwrap_or_default();

        Self {
            method: request.method().clone(),
            path: request.path().to_owned(),
            query,
            headers,
            cookies,
            body: Vec::new(),
        }
    }

    pub fn with_body(mut self, body: impl Into<Vec<u8>>) -> Self {
        self.body = body.into();
        self
    }

    pub fn method(&self) -> &Method {
        &self.method
    }

    pub fn path(&self) -> &str {
        &self.path
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.query.get(key).map(String::as_str)
    }

    pub fn post(&self, key: &str) -> Option<String> {
        self.post_all(key).into_iter().next()
    }

    pub fn post_all(&self, key: &str) -> Vec<String> {
        url::form_urlencoded::parse(&self.body)
            .filter(|(name, _)| name == key)
            .map(|(_, value)| value.into_owned())
            .collect()
    }

    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .get(&name.to_ascii_lowercase())
            .map(String::as_str)
    }

    pub fn cookie(&self, name: &str) -> Option<&str> {
        self.cookies.get(name).map(String::as_str)
    }

    pub fn body(&self) -> &[u8] {
        &self.body
    }

    pub fn raw_input_stream(&self) -> &[u8] {
        self.body()
    }

    pub fn server(&self, name: &str) -> Option<&str> {
        self.header(name.strip_prefix("HTTP_").unwrap_or(name))
    }

    pub fn is_ajax_request(&self) -> bool {
        self.header("x-requested-with")
            .is_some_and(|value| value.eq_ignore_ascii_case("XMLHttpRequest"))
    }

    pub fn user_agent(&self) -> CiUserAgent {
        CiUserAgent::parse(self.header("user-agent").unwrap_or_default().to_owned()).with_headers(
            self.header("accept-language")
                .unwrap_or_default()
                .to_owned(),
            self.header("accept-charset").unwrap_or_default().to_owned(),
            self.header("referer").map(str::to_owned),
        )
    }

    pub fn form<T: DeserializeOwned>(&self) -> Result<T, String> {
        serde_urlencoded::from_bytes(&self.body).map_err(|error| error.to_string())
    }

    pub fn json<T: DeserializeOwned>(&self) -> Result<T, String> {
        serde_json::from_slice(&self.body).map_err(|error| error.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use actix_web::test as actix_test;

    #[actix_web::test]
    async fn reads_request_method_path_query_and_headers() {
        let request = actix_test::TestRequest::get()
            .uri("/users?name=Rust%20User&empty=")
            .insert_header(("x-request-id", "abc"))
            .insert_header(("X-Requested-With", "XMLHttpRequest"))
            .insert_header(("User-Agent", "Mozilla/5.0 Chrome/120.0"))
            .insert_header(("Cookie", "ci_session=session-1; theme=dark"))
            .to_http_request();
        let input = CiInput::from_request(&request);

        assert_eq!(input.method(), Method::GET);
        assert_eq!(input.path(), "/users");
        assert_eq!(input.get("name"), Some("Rust User"));
        assert_eq!(input.get("empty"), Some(""));
        assert_eq!(input.header("x-request-id"), Some("abc"));
        assert_eq!(input.header("X-REQUEST-ID"), Some("abc"));
        assert!(input.is_ajax_request());
        assert_eq!(input.cookie("ci_session"), Some("session-1"));
        assert_eq!(input.cookie("theme"), Some("dark"));
        assert_eq!(input.user_agent().browser(), Some("Chrome"));
    }

    #[derive(Debug, serde::Deserialize, PartialEq)]
    struct FormInput {
        name: String,
    }

    #[test]
    fn parses_form_and_json_bodies() {
        let request = actix_test::TestRequest::post()
            .uri("/submit")
            .to_http_request();
        let form_input: FormInput = CiInput::from_request(&request)
            .with_body("name=Rust")
            .form()
            .unwrap();
        assert_eq!(
            form_input,
            FormInput {
                name: "Rust".into()
            }
        );

        let post_input: String = CiInput::from_request(&request)
            .with_body("name=Rust&name=Ignored")
            .post("name")
            .unwrap();
        assert_eq!(post_input, "Rust");
        assert_eq!(
            CiInput::from_request(&request)
                .with_body("name=Rust&name=Again")
                .post_all("name"),
            vec!["Rust", "Again"]
        );

        let json_input: FormInput = CiInput::from_request(&request)
            .with_body(r#"{"name":"Rust"}"#)
            .json()
            .unwrap();
        assert_eq!(
            json_input,
            FormInput {
                name: "Rust".into()
            }
        );
    }
}
