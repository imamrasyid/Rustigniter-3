//! Port of `application/config/profiler.php`.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CiProfilerConfig {
    pub config: bool,
    pub queries: bool,
    pub benchmarks: bool,
    pub get: bool,
    pub post: bool,
    pub uri_string: bool,
    pub controller_info: bool,
    pub memory_usage: bool,
    pub http_headers: bool,
    pub session_data: bool,
    pub query_toggle_count: usize,
}

impl Default for CiProfilerConfig {
    fn default() -> Self {
        Self {
            config: true,
            queries: true,
            benchmarks: true,
            get: true,
            post: true,
            uri_string: true,
            controller_info: true,
            memory_usage: true,
            http_headers: true,
            session_data: true,
            query_toggle_count: 25,
        }
    }
}
