use super::CiHelpers;
use crate::system::core::common::escape_html;

pub fn form_open(action: &str) -> String {
    format!("<form action=\"{}\" method=\"post\">", escape_html(action))
}

pub fn form_close() -> &'static str {
    "</form>"
}

pub fn register(helpers: &mut CiHelpers) {
    helpers.register("form_open", |args| {
        Ok(form_open(args.first().map(String::as_str).unwrap_or("")))
    });
    helpers.register("form_close", |_| Ok(form_close().into()));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_form_tags() {
        let mut helpers = CiHelpers::default();
        register(&mut helpers);
        assert_eq!(
            helpers.call("form_open", &["/save".into()]).unwrap(),
            "<form action=\"/save\" method=\"post\">"
        );
        assert_eq!(helpers.call("form_close", &[]).unwrap(), "</form>");
    }
}
