use std::fmt::Write;

#[derive(Clone, Debug, Default)]
pub struct CiTable {
    headings: Vec<String>,
    rows: Vec<Vec<String>>,
    table_class: Option<String>,
}
impl CiTable {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn set_heading(mut self, headings: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.headings = headings.into_iter().map(Into::into).collect();
        self
    }
    pub fn set_template_class(mut self, class: impl Into<String>) -> Self {
        self.table_class = Some(class.into());
        self
    }
    pub fn add_row(mut self, row: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.rows.push(row.into_iter().map(Into::into).collect());
        self
    }
    pub fn clear(&mut self) {
        self.headings.clear();
        self.rows.clear();
    }
    pub fn generate(&self) -> String {
        let class = self
            .table_class
            .as_deref()
            .map(|c| format!(" class=\"{}\"", escape(c)))
            .unwrap_or_default();
        let mut html = format!("<table{}>", class);
        if !self.headings.is_empty() {
            html.push_str("<thead><tr>");
            for heading in &self.headings {
                let _ = write!(html, "<th>{}</th>", escape(heading));
            }
            html.push_str("</tr></thead>");
        }
        html.push_str("<tbody>");
        for row in &self.rows {
            html.push_str("<tr>");
            for cell in row {
                let _ = write!(html, "<td>{}</td>", escape(cell));
            }
            html.push_str("</tr>");
        }
        html.push_str("</tbody></table>");
        html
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
    fn generates_escaped_table() {
        let html = CiTable::new()
            .set_template_class("users")
            .set_heading(["Name", "Role"])
            .add_row(["<Ada>", "admin"])
            .generate();
        assert!(html.contains("class=\"users\""));
        assert!(html.contains("&lt;Ada&gt;"));
        assert!(html.contains("<th>Role</th>"));
    }
}
