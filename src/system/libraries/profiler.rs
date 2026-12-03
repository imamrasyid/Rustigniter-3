use std::{
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CiProfileEntry {
    pub label: String,
    pub elapsed: Duration,
}

#[derive(Clone, Default)]
pub struct CiProfiler {
    started: InstantHolder,
    entries: Arc<Mutex<Vec<CiProfileEntry>>>,
    queries: Arc<Mutex<Vec<String>>>,
}

#[derive(Clone)]
struct InstantHolder(Arc<Instant>);
impl Default for InstantHolder {
    fn default() -> Self {
        Self(Arc::new(Instant::now()))
    }
}

impl CiProfiler {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn mark(&self, label: impl Into<String>) {
        let elapsed = self.started.0.elapsed();
        if let Ok(mut entries) = self.entries.lock() {
            entries.push(CiProfileEntry {
                label: label.into(),
                elapsed,
            });
        }
    }
    pub fn record_query(&self, sql: impl Into<String>) {
        if let Ok(mut queries) = self.queries.lock() {
            queries.push(sql.into());
        }
    }
    pub fn entries(&self) -> Vec<CiProfileEntry> {
        self.entries.lock().map(|e| e.clone()).unwrap_or_default()
    }
    pub fn queries(&self) -> Vec<String> {
        self.queries.lock().map(|q| q.clone()).unwrap_or_default()
    }
    pub fn elapsed(&self) -> Duration {
        self.started.0.elapsed()
    }
    pub fn render_html(&self) -> String {
        let entries = self.entries();
        let queries = self.queries();
        let mut html = format!(
            "<section class=\"ci-profiler\"><h2>Profiler</h2><p>Elapsed: {} ms</p><h3>Benchmarks</h3><ul>",
            self.elapsed().as_millis()
        );
        for entry in entries {
            html.push_str(&format!(
                "<li>{}: {} ms</li>",
                escape(&entry.label),
                entry.elapsed.as_millis()
            ));
        }
        html.push_str("</ul><h3>Queries</h3><ol>");
        for query in queries {
            html.push_str(&format!("<li><code>{}</code></li>", escape(&query)));
        }
        html.push_str("</ol></section>");
        html
    }
}
fn escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn records_and_renders_safe_profile() {
        let profiler = CiProfiler::new();
        profiler.mark("controller");
        profiler.record_query("SELECT <secret>");
        assert_eq!(profiler.entries().len(), 1);
        let html = profiler.render_html();
        assert!(html.contains("controller"));
        assert!(html.contains("SELECT &lt;secret&gt;"));
    }
}
