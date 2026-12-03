//! Port of `system/language/english/date_lang.php`.

pub fn lines() -> &'static [(&'static str, &'static str)] {
    &[
        ("date_year", "Year"),
        ("date_years", "Years"),
        ("date_month", "Month"),
        ("date_months", "Months"),
        ("date_week", "Week"),
        ("date_weeks", "Weeks"),
        ("date_day", "Day"),
        ("date_days", "Days"),
        ("date_hour", "Hour"),
        ("date_hours", "Hours"),
        ("date_minute", "Minute"),
        ("date_minutes", "Minutes"),
        ("date_second", "Second"),
        ("date_seconds", "Seconds"),
    ]
}
