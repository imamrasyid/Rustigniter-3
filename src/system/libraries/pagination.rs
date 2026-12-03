use std::fmt::Write;

#[derive(Clone, Debug)]
pub struct CiPagination {
    pub base_url: String,
    pub total_rows: usize,
    pub per_page: usize,
    pub current_page: usize,
    pub num_links: usize,
    pub first_link: String,
    pub last_link: String,
    pub next_link: String,
    pub prev_link: String,
}

impl Default for CiPagination {
    fn default() -> Self {
        Self {
            base_url: String::new(),
            total_rows: 0,
            per_page: 10,
            current_page: 0,
            num_links: 2,
            first_link: "First".into(),
            last_link: "Last".into(),
            next_link: "&gt;".into(),
            prev_link: "&lt;".into(),
        }
    }
}

impl CiPagination {
    pub fn new(base_url: impl Into<String>, total_rows: usize, per_page: usize) -> Self {
        Self {
            base_url: base_url.into(),
            total_rows,
            per_page: per_page.max(1),
            ..Self::default()
        }
    }

    pub fn total_pages(&self) -> usize {
        self.total_rows.div_ceil(self.per_page)
    }

    pub fn offset(&self) -> usize {
        self.current_page.min(self.total_pages().saturating_sub(1)) * self.per_page
    }

    pub fn create_links(&self) -> String {
        let pages = self.total_pages();
        if pages <= 1 {
            return String::new();
        }
        let current = self.current_page.min(pages - 1);
        let mut out = String::new();
        if current > 0 {
            link(&mut out, &self.base_url, 0, &self.first_link);
            link(&mut out, &self.base_url, current - 1, &self.prev_link);
        }
        let start = current.saturating_sub(self.num_links);
        let end = (current + self.num_links + 1).min(pages);
        for page in start..end {
            if page == current {
                let _ = write!(out, "<strong>{}</strong>", page + 1);
            } else {
                link(&mut out, &self.base_url, page, &(page + 1).to_string());
            }
        }
        if current + 1 < pages {
            link(&mut out, &self.base_url, current + 1, &self.next_link);
            link(&mut out, &self.base_url, pages - 1, &self.last_link);
        }
        out
    }
}

fn link(out: &mut String, base: &str, page: usize, label: &str) {
    let separator = if base.contains('?') { '&' } else { '?' };
    let _ = write!(
        out,
        "<a href=\"{}{}per_page={}\">{}</a>",
        base, separator, page, label
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn matches_ci3_pagination_shape() {
        let mut pagination = CiPagination::new("/users", 25, 10);
        pagination.current_page = 1;
        assert_eq!(pagination.total_pages(), 3);
        assert_eq!(pagination.offset(), 10);
        assert!(pagination.create_links().contains("<strong>2</strong>"));
        assert!(pagination.create_links().contains("/users?per_page=0"));
    }
}
