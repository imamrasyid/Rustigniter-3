//! Port of `system/helpers/security_helper.php`.

use super::CiHelpers;
use crate::system::core::security::CiSecurity;

pub struct CiSecurityHelper;

impl CiSecurityHelper {
    /// Sanitizes a filename using `CiSecurity::sanitize_filename`.
    pub fn sanitize_filename(filename: &str, relative_path: bool) -> String {
        let _ = relative_path;
        CiSecurity::default()
            .sanitize_filename(filename)
            .into_owned()
    }

    /// Strips `<img>` tags from a string, keeping their `src` attribute value.
    pub fn strip_image_tags(input: &str) -> String {
        let mut out = String::with_capacity(input.len());
        let mut rest = input;
        while let Some(start) = rest.to_ascii_lowercase().find("<img") {
            out.push_str(&rest[..start]);
            let after_img = &rest[start..];
            if let Some(end) = after_img.find('>') {
                let tag = &after_img[..=end];
                if let Some(src) = Self::extract_attr(tag, "src") {
                    out.push_str(src);
                }
                rest = &after_img[end + 1..];
            } else {
                out.push_str(after_img);
                rest = "";
                break;
            }
        }
        out.push_str(rest);
        out
    }

    fn extract_attr<'a>(tag: &'a str, attr: &str) -> Option<&'a str> {
        let lower = tag.to_ascii_lowercase();
        let needle = format!("{attr}=");
        let idx = lower.find(&needle)?;
        let after = tag[idx + needle.len()..].trim_start();
        let quote = after.chars().next()?;
        if quote == '"' || quote == '\'' {
            let inner = &after[1..];
            let end = inner.find(quote)?;
            Some(&inner[..end])
        } else {
            None
        }
    }

    /// Converts PHP tags (`<?`, `?>`) to HTML entities.
    pub fn encode_php_tags(input: &str) -> String {
        input.replace("<?", "&lt;?").replace("?>", "?&gt;")
    }
}

pub fn register(helpers: &mut CiHelpers) {
    helpers.register("sanitize_filename", |args| {
        let name = args.first().map(String::as_str).unwrap_or("");
        Ok(CiSecurityHelper::sanitize_filename(name, false))
    });
    helpers.register("strip_image_tags", |args| {
        let input = args.first().map(String::as_str).unwrap_or("");
        Ok(CiSecurityHelper::strip_image_tags(input))
    });
    helpers.register("encode_php_tags", |args| {
        let input = args.first().map(String::as_str).unwrap_or("");
        Ok(CiSecurityHelper::encode_php_tags(input))
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn security_helpers_work() {
        assert_eq!(
            CiSecurityHelper::encode_php_tags("<?php echo 'hi'; ?>"),
            "&lt;?php echo 'hi'; ?&gt;"
        );
        assert_eq!(
            CiSecurityHelper::strip_image_tags(
                "Look: <img src=\"https://example.com/a.png\" alt=\"x\">!"
            ),
            "Look: https://example.com/a.png!"
        );
        assert_eq!(
            CiSecurityHelper::sanitize_filename("../secret/file.txt", false),
            "..secretfile.txt"
        );
    }
}
