use askama::Template;
use std::time::Instant;

use crate::application::views::WelcomeMessage;
use crate::system::{CiController, CiError, CiInput, CiOutput, CiViewContext, CiViewRenderer};

fn view_renderer() -> CiViewRenderer {
    let mut renderer = CiViewRenderer::default();
    renderer.register("welcome_message", |context| {
        let page = WelcomeMessage {
            environment: context.get("environment").unwrap_or("development"),
            version: context.get("version").unwrap_or("3.1.13-rs"),
            elapsed_seconds: context
                .get("elapsed_seconds")
                .and_then(|value| value.parse().ok())
                .unwrap_or_default(),
        };
        page.render()
            .map_err(|error| CiError::Internal(error.to_string()))
    });
    renderer
}

pub struct WelcomeController;

impl CiController for WelcomeController {
    fn dispatch(&self, method: &str, _input: &CiInput) -> Result<CiOutput, CiError> {
        if method != "index" {
            return Err(CiError::NotFound);
        }
        let started = Instant::now();
        let context = CiViewContext::new()
            .with("environment", "development")
            .with("version", "3.1.13-rs")
            .with(
                "elapsed_seconds",
                started.elapsed().as_secs_f64().to_string(),
            );
        Ok(CiOutput::new(
            view_renderer().render("welcome_message", &context)?,
        ))
    }
}
