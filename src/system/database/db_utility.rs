//! Port of `system/database/DB_utility.php`.

use super::db_result::CiDbResult;

pub struct CiDbUtility;

impl CiDbUtility {
    /// Exports a `CiDbResult` into CSV format.
    pub fn csv_from_result(
        result: &CiDbResult,
        delimiter: &str,
        newline: &str,
        enclosure: &str,
    ) -> String {
        let rows = result.result_array();
        let Some(first) = rows.first() else {
            return String::new();
        };
        let mut headers: Vec<&str> = first.keys().map(String::as_str).collect();
        headers.sort_unstable();

        let mut out = String::new();
        let header_line: Vec<String> = headers
            .iter()
            .map(|h| format!("{enclosure}{h}{enclosure}"))
            .collect();
        out.push_str(&header_line.join(delimiter));
        out.push_str(newline);

        for row in rows {
            let vals: Vec<String> = headers
                .iter()
                .map(|h| {
                    let v = row
                        .get(*h)
                        .map(|val| format!("{val:?}"))
                        .unwrap_or_default();
                    format!("{enclosure}{v}{enclosure}")
                })
                .collect();
            out.push_str(&vals.join(delimiter));
            out.push_str(newline);
        }
        out
    }
}
