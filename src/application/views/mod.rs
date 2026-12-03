use askama::Template;

#[derive(Template)]
#[template(path = "welcome_message.html")]
pub struct WelcomeMessage<'a> {
    pub environment: &'a str,
    pub version: &'a str,
    pub elapsed_seconds: f64,
}

#[derive(Template)]
#[template(path = "error_page.html")]
pub struct ErrorPage<'a> {
    pub status: u16,
    pub message: &'a str,
}
