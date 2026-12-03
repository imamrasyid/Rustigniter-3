//! Port of `system/helpers/date_helper.php`.

use chrono::{DateTime, NaiveDate, Utc};

pub struct CiDate;

impl CiDate {
    /// Returns the current Unix timestamp in seconds.
    pub fn now() -> i64 {
        Utc::now().timestamp()
    }

    /// Formats a Unix timestamp using a `chrono` strftime format string.
    pub fn mdate(format: &str, timestamp: Option<i64>) -> String {
        let ts = timestamp.unwrap_or_else(Self::now);
        let dt = DateTime::<Utc>::from_timestamp(ts, 0).unwrap_or_else(Utc::now);
        dt.format(format).to_string()
    }

    /// Returns the number of days in a given `month` (1..=12) and `year`.
    pub fn days_in_month(month: u32, year: i32) -> u32 {
        if !(1..=12).contains(&month) {
            return 0;
        }
        let next_month = if month == 12 {
            NaiveDate::from_ymd_opt(year + 1, 1, 1)
        } else {
            NaiveDate::from_ymd_opt(year, month + 1, 1)
        };
        let current_month = NaiveDate::from_ymd_opt(year, month, 1);
        match (current_month, next_month) {
            (Some(c), Some(n)) => (n - c).num_days() as u32,
            _ => 0,
        }
    }

    /// Formats a duration between `seconds` and `time` into a human-readable timespan.
    pub fn timespan(seconds: i64, time: Option<i64>, units: usize) -> String {
        let now = time.unwrap_or_else(Self::now);
        let mut diff = (now - seconds).max(0);
        if diff == 0 {
            return "1 Second".into();
        }
        let buckets = [
            ("Year", 31_536_000),
            ("Month", 2_628_000),
            ("Week", 604_800),
            ("Day", 86_400),
            ("Hour", 3_600),
            ("Minute", 60),
            ("Second", 1),
        ];
        let mut parts = Vec::new();
        for (label, secs) in buckets {
            if parts.len() >= units.max(1) {
                break;
            }
            let count = diff / secs;
            if count > 0 {
                diff %= secs;
                let suffix = if count == 1 { "" } else { "s" };
                parts.push(format!("{count} {label}{suffix}"));
            }
        }
        parts.join(", ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn date_helpers_work() {
        assert_eq!(CiDate::days_in_month(2, 2024), 29);
        assert_eq!(CiDate::days_in_month(2, 2023), 28);
        assert_eq!(CiDate::days_in_month(12, 2024), 31);
        assert_eq!(CiDate::mdate("%Y-%m-%d", Some(0)), "1970-01-01");
        assert_eq!(
            CiDate::timespan(0, Some(3661), 3),
            "1 Hour, 1 Minute, 1 Second"
        );
    }
}
