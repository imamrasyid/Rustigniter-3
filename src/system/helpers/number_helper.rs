//! Port of `system/helpers/number_helper.php`.

use super::CiHelpers;

pub struct CiNumber;

impl CiNumber {
    /// Formats a byte count into a human-readable string (e.g. `"1.5 MB"`).
    pub fn byte_format(num: f64, precision: usize) -> String {
        let (value, unit) = if num >= 1_000_000_000_000.0 {
            (num / 1_099_511_627_776.0, "TB")
        } else if num >= 1_000_000_000.0 {
            (num / 1_073_741_824.0, "GB")
        } else if num >= 1_000_000.0 {
            (num / 1_048_576.0, "MB")
        } else if num >= 1_000.0 {
            (num / 1024.0, "KB")
        } else {
            return format!("{:.0} Bytes", num);
        };
        format!("{value:.precision$} {unit}")
    }
}

pub fn register(helpers: &mut CiHelpers) {
    helpers.register("byte_format", |args| {
        let num = args
            .first()
            .and_then(|s| s.parse::<f64>().ok())
            .unwrap_or(0.0);
        let precision = args
            .get(1)
            .and_then(|s| s.parse::<usize>().ok())
            .unwrap_or(1);
        Ok(CiNumber::byte_format(num, precision))
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_bytes_into_units() {
        assert_eq!(CiNumber::byte_format(512.0, 1), "512 Bytes");
        assert_eq!(CiNumber::byte_format(1024.0, 1), "1.0 KB");
        assert_eq!(CiNumber::byte_format(1_048_576.0, 2), "1.00 MB");
        assert_eq!(CiNumber::byte_format(1_073_741_824.0, 1), "1.0 GB");
    }
}
