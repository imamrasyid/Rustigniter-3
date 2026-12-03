use actix_web::{HttpResponse, ResponseError, http::StatusCode};
use askama::Template;
use std::fmt::{Display, Formatter};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CiError {
    NotFound,
    MethodNotAllowed,
    BadRequest(String),
    Internal(String),
}

impl Display for CiError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotFound => formatter.write_str("404 Page Not Found"),
            Self::MethodNotAllowed => formatter.write_str("405 Method Not Allowed"),
            Self::BadRequest(message) | Self::Internal(message) => formatter.write_str(message),
        }
    }
}

impl ResponseError for CiError {
    fn status_code(&self) -> StatusCode {
        match self {
            Self::NotFound => StatusCode::NOT_FOUND,
            Self::MethodNotAllowed => StatusCode::METHOD_NOT_ALLOWED,
            Self::BadRequest(_) => StatusCode::BAD_REQUEST,
            Self::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    fn error_response(&self) -> HttpResponse {
        let message = match self {
            Self::NotFound => "The page you requested was not found.",
            Self::MethodNotAllowed => "The requested method is not allowed.",
            Self::BadRequest(message) | Self::Internal(message) => message,
        };
        let page = crate::application::views::ErrorPage {
            status: self.status_code().as_u16(),
            message,
        };
        if let Ok(body) = page.render() {
            return HttpResponse::build(self.status_code())
                .content_type("text/html; charset=utf-8")
                .body(body);
        }
        HttpResponse::build(self.status_code())
            .content_type("text/plain; charset=utf-8")
            .body(self.to_string())
    }
}
