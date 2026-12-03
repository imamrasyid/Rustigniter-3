use chrono::{Datelike, NaiveDate};

#[derive(Clone, Debug)]
pub struct CiCalendar {
    day_names: [String; 7],
    month_names: [String; 12],
    first_day: u32,
}

impl Default for CiCalendar {
    fn default() -> Self {
        Self {
            day_names: ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"].map(str::to_owned),
            month_names: [
                "January",
                "February",
                "March",
                "April",
                "May",
                "June",
                "July",
                "August",
                "September",
                "October",
                "November",
                "December",
            ]
            .map(str::to_owned),
            first_day: 0,
        }
    }
}

impl CiCalendar {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn first_day(mut self, day: u32) -> Self {
        self.first_day = day.min(6);
        self
    }
    pub fn render(&self, year: i32, month: u32) -> Option<String> {
        let first = NaiveDate::from_ymd_opt(year, month, 1)?;
        let days = match month {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 if first.with_day(29).is_some() => 29,
            2 => 28,
            _ => return None,
        };
        let mut html = format!(
            "<table class=\"calendar\"><caption>{} {}</caption><thead><tr>",
            self.month_names[(month - 1) as usize],
            year
        );
        for offset in 0..7 {
            html.push_str(&format!(
                "<th>{}</th>",
                self.day_names[((self.first_day + offset) % 7) as usize]
            ));
        }
        html.push_str("</tr></thead><tbody><tr>");
        let start = (first.weekday().num_days_from_sunday() + 7 - self.first_day) % 7;
        for _ in 0..start {
            html.push_str("<td></td>");
        }
        for day in 1..=days {
            let date = NaiveDate::from_ymd_opt(year, month, day).unwrap();
            html.push_str(&format!("<td data-date=\"{}\">{}</td>", date, day));
            if (start + day).is_multiple_of(7) {
                html.push_str("</tr><tr>");
            }
        }
        html.push_str("</tr></tbody></table>");
        Some(html)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn renders_leap_year_calendar() {
        let html = CiCalendar::new().render(2024, 2).unwrap();
        assert!(html.contains("February 2024"));
        assert!(html.contains("data-date=\"2024-02-29\""));
        assert!(CiCalendar::new().render(2024, 13).is_none());
    }
}
