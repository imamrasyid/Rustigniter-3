//! Port of `system/helpers/typography_helper.php`.

use super::CiHelpers;
use crate::system::libraries::typography::CiTypography;

pub struct CiTypographyHelper;

impl CiTypographyHelper {
    pub fn auto_typography(input: &str, reduce_linebreaks: bool) -> String {
        CiTypography.auto_typography(input, reduce_linebreaks)
    }

    pub fn nl2br_except_pre(input: &str) -> String {
        CiTypography.nl2br_except_pre(input)
    }
}

pub fn register(helpers: &mut CiHelpers) {
    helpers.register("auto_typography", |args| {
        let input = args.first().map(String::as_str).unwrap_or("");
        Ok(CiTypographyHelper::auto_typography(input, false))
    });
    helpers.register("nl2br_except_pre", |args| {
        let input = args.first().map(String::as_str).unwrap_or("");
        Ok(CiTypographyHelper::nl2br_except_pre(input))
    });
}
