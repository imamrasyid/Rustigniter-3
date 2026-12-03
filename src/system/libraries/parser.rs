use std::collections::HashMap;

#[derive(Clone, Debug, Default)]
pub struct CiParser {
    escape: bool,
}

impl CiParser {
    pub fn new() -> Self {
        Self { escape: true }
    }
    pub fn escape(mut self, enabled: bool) -> Self {
        self.escape = enabled;
        self
    }
    pub fn parse(&self, template: &str, data: &HashMap<String, String>) -> String {
        let mut rendered = template.to_owned();
        for (key, value) in data {
            let value = if self.escape {
                escape(value)
            } else {
                value.clone()
            };
            rendered = rendered.replace(&format!("{{{key}}}"), &value);
        }
        rendered
    }
    pub fn parse_loop(
        &self,
        template: &str,
        name: &str,
        rows: &[HashMap<String, String>],
    ) -> String {
        let open = format!("{{{name}}}");
        let close = format!("{{/{name}}}");
        let Some(start) = template.find(&open) else {
            return template.to_owned();
        };
        let Some(relative_end) = template[start + open.len()..].find(&close) else {
            return template.to_owned();
        };
        let end = start + open.len() + relative_end;
        let body = &template[start + open.len()..end];
        let mut output = String::new();
        for row in rows {
            output.push_str(&self.parse(body, row));
        }
        format!(
            "{}{}{}",
            &template[..start],
            output,
            &template[end + close.len()..]
        )
    }
}

fn escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#x27;")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn renders_values_and_loops_safely() {
        let parser = CiParser::new();
        let mut data = HashMap::new();
        data.insert("title".into(), "<Welcome>".into());
        assert_eq!(
            parser.parse("<h1>{title}</h1>", &data),
            "<h1>&lt;Welcome&gt;</h1>"
        );
        let mut a = HashMap::new();
        a.insert("name".into(), "A".into());
        let mut b = HashMap::new();
        b.insert("name".into(), "B".into());
        assert_eq!(
            parser.parse_loop("{users}<li>{name}</li>{/users}", "users", &[a, b]),
            "<li>A</li><li>B</li>"
        );
    }
}
