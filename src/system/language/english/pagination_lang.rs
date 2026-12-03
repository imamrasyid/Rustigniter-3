//! Port of `system/language/english/pagination_lang.php`.

pub fn lines() -> &'static [(&'static str, &'static str)] {
    &[
        ("pagination_first_link", "&lsaquo; First"),
        ("pagination_next_link", "&gt;"),
        ("pagination_prev_link", "&lt;"),
        ("pagination_last_link", "Last &rsaquo;"),
    ]
}
