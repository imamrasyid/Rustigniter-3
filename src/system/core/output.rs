use actix_web::{
    HttpResponse,
    http::{
        StatusCode,
        header::SET_COOKIE,
        header::{HeaderName, LOCATION},
    },
};
use serde::Serialize;

#[derive(Debug)]
pub struct CiOutput {
    status: StatusCode,
    headers: Vec<(HeaderName, String)>,
    body: String,
}

impl CiOutput {
    pub fn new(body: impl Into<String>) -> Self {
        Self {
            status: StatusCode::OK,
            headers: Vec::new(),
            body: body.into(),
        }
    }

    pub fn status(mut self, status: StatusCode) -> Self {
        self.status = status;
        self
    }

    pub fn header(mut self, name: HeaderName, value: impl Into<String>) -> Self {
        self.headers.push((name, value.into()));
        self
    }

    pub fn has_header(&self, name: &HeaderName) -> bool {
        self.headers.iter().any(|(header, _)| header == name)
    }

    pub fn into_response(self) -> HttpResponse {
        let mut response = HttpResponse::build(self.status);
        for (name, value) in self.headers {
            response.insert_header((name, value));
        }
        response.body(self.body)
    }

    pub fn json<T: Serialize>(value: &T) -> Result<Self, String> {
        let body = serde_json::to_string(value).map_err(|error| error.to_string())?;
        Ok(Self::new(body).header(
            HeaderName::from_static("content-type"),
            "application/json; charset=utf-8",
        ))
    }

    pub fn redirect(location: impl Into<String>, status: StatusCode) -> Self {
        Self::new(String::new())
            .status(status)
            .header(LOCATION, location)
    }

    pub fn cookie(
        self,
        name: impl Into<String>,
        value: impl Into<String>,
        max_age_seconds: Option<u64>,
    ) -> Self {
        let mut header = format!(
            "{}={}; Path=/; HttpOnly; SameSite=Lax",
            name.into(),
            value.into()
        );
        if let Some(max_age) = max_age_seconds {
            header.push_str(&format!("; Max-Age={max_age}"));
        }
        self.header(SET_COOKIE, header)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use actix_web::http::header::CONTENT_TYPE;

    #[test]
    fn builds_status_headers_and_body() {
        let response = CiOutput::new("ok")
            .status(StatusCode::CREATED)
            .header(CONTENT_TYPE, "text/plain")
            .into_response();

        assert_eq!(response.status(), StatusCode::CREATED);
        assert_eq!(response.headers().get(CONTENT_TYPE).unwrap(), "text/plain");
    }

    #[test]
    fn builds_json_and_redirect_responses() {
        let json = CiOutput::json(&serde_json::json!({"ok": true}))
            .unwrap()
            .into_response();
        assert_eq!(json.status(), StatusCode::OK);
        assert_eq!(
            json.headers().get("content-type").unwrap(),
            "application/json; charset=utf-8"
        );

        let redirect = CiOutput::redirect("/login", StatusCode::FOUND).into_response();
        assert_eq!(redirect.status(), StatusCode::FOUND);
        assert_eq!(redirect.headers().get(LOCATION).unwrap(), "/login");

        let cookie = CiOutput::new("ok")
            .cookie("theme", "dark", Some(3600))
            .into_response();
        assert_eq!(
            cookie.headers().get(SET_COOKIE).unwrap(),
            "theme=dark; Path=/; HttpOnly; SameSite=Lax; Max-Age=3600"
        );
    }
}
