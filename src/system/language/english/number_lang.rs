//! Port of `system/language/english/number_lang.php`.

pub fn lines() -> &'static [(&'static str, &'static str)] {
    &[
        ("terabyte_abbr", "TB"),
        ("gigabyte_abbr", "GB"),
        ("megabyte_abbr", "MB"),
        ("kilobyte_abbr", "KB"),
        ("bytes", "Bytes"),
    ]
}
