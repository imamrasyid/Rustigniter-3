//! Port of `application/config/memcached.php`.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CiMemcachedConfig {
    pub hostname: String,
    pub port: u16,
    pub weight: u32,
}

impl Default for CiMemcachedConfig {
    fn default() -> Self {
        Self {
            hostname: "127.0.0.1".into(),
            port: 11211,
            weight: 1,
        }
    }
}
