//! Port of `application/config/user_agents.php`.

pub fn platforms() -> &'static [(&'static str, &'static str)] {
    &[
        ("windows nt 10.0", "Windows 10"),
        ("windows nt 6.3", "Windows 8.1"),
        ("windows nt 6.2", "Windows 8"),
        ("windows nt 6.1", "Windows 7"),
        ("mac os x", "Mac OS X"),
        ("linux", "Linux"),
        ("android", "Android"),
        ("iphone", "iOS"),
    ]
}

pub fn browsers() -> &'static [(&'static str, &'static str)] {
    &[
        ("OPR", "Opera"),
        ("Edg", "Edge"),
        ("Chrome", "Chrome"),
        ("Firefox", "Firefox"),
        ("Safari", "Safari"),
    ]
}
