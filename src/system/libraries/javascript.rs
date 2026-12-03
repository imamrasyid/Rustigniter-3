#[derive(Clone, Debug, Default)]
pub struct CiJavascript {
    statements: Vec<String>,
}

impl CiJavascript {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn ready(mut self, body: impl Into<String>) -> Self {
        self.statements.push(format!(
            "document.addEventListener('DOMContentLoaded', function() {{{}}});",
            body.into()
        ));
        self
    }

    pub fn event(mut self, selector: &str, event: &str, body: &str) -> Self {
        self.statements.push(format!(
            "document.querySelector('{}').addEventListener('{}', function(event) {{{}}});",
            escape_js(selector),
            escape_js(event),
            body
        ));
        self
    }

    pub fn statement(mut self, statement: impl Into<String>) -> Self {
        self.statements.push(statement.into());
        self
    }

    pub fn compile(&self) -> String {
        self.statements.join("\n")
    }
}

fn escape_js(value: &str) -> String {
    value.replace('\\', "\\\\").replace('\'', "\\'")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_ci3_style_javascript_statements() {
        let script = CiJavascript::new()
            .ready("console.log('ready');")
            .event("#save", "click", "save();")
            .compile();
        assert!(script.contains("DOMContentLoaded"));
        assert!(script.contains("#save"));
        assert!(script.contains("click"));
    }
}
