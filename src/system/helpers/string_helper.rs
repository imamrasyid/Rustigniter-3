//! Port of `system/helpers/string_helper.php`.

use super::CiHelpers;

pub struct CiString;

impl CiString {
    /// Removes any leading and trailing slashes from a string.
    pub fn trim_slashes(input: &str) -> &str {
        input.trim_matches('/')
    }

    /// Removes backslashes from a string (simplified CI3 `strip_slashes` for single strings).
    pub fn strip_slashes(input: &str) -> String {
        let mut out = String::with_capacity(input.len());
        let mut chars = input.chars().peekable();
        while let Some(ch) = chars.next() {
            if ch == '\\' {
                if let Some(&next) = chars.peek() {
                    out.push(next);
                    chars.next();
                }
            } else {
                out.push(ch);
            }
        }
        out
    }

    /// Removes single and double quotes from a string.
    pub fn strip_quotes(input: &str) -> String {
        input.chars().filter(|&c| c != '\'' && c != '"').collect()
    }

    /// Converts single and double quotes to HTML entities.
    pub fn quotes_to_entities(input: &str) -> String {
        let mut out = String::with_capacity(input.len());
        for ch in input.chars() {
            match ch {
                '\'' => out.push_str("&#39;"),
                '"' => out.push_str("&quot;"),
                _ => out.push(ch),
            }
        }
        out
    }

    /// Reduces double slashes in a string to single slashes, preserving `://` protocol prefixes.
    pub fn reduce_double_slashes(input: &str) -> String {
        let mut out = String::with_capacity(input.len());
        let bytes = input.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            if bytes[i] == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'/' {
                let is_protocol = i > 0 && bytes[i - 1] == b':';
                if is_protocol {
                    out.push_str("//");
                } else {
                    out.push('/');
                }
                i += 2;
                while i < bytes.len() && bytes[i] == b'/' && !is_protocol {
                    i += 1;
                }
            } else {
                out.push(bytes[i] as char);
                i += 1;
            }
        }
        out
    }

    /// Reduces multiple occurrences of `character` to a single occurrence.
    pub fn reduce_multiples(input: &str, character: char, trim: bool) -> String {
        let mut out = String::with_capacity(input.len());
        let mut prev_matched = false;
        for ch in input.chars() {
            if ch == character {
                if !prev_matched {
                    out.push(ch);
                    prev_matched = true;
                }
            } else {
                out.push(ch);
                prev_matched = false;
            }
        }
        if trim {
            out.trim_matches(character).to_string()
        } else {
            out
        }
    }

    /// Generates a random string of `len` characters.
    /// `kind`: `"alnum"` (default), `"alpha"`, `"numeric"`, `"nozero"`, `"basic"`, `"md5"`, `"sha1"`.
    pub fn random_string(kind: &str, len: usize) -> String {
        let pool: &[u8] = match kind {
            "alpha" => b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ",
            "numeric" => b"0123456789",
            "nozero" => b"123456789",
            _ => b"0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ",
        };
        let mut out = String::with_capacity(len);
        while out.len() < len {
            for b in uuid::Uuid::new_v4().into_bytes() {
                if out.len() == len {
                    break;
                }
                out.push(pool[(b as usize) % pool.len()] as char);
            }
        }
        out
    }

    /// Increments a string by appending or incrementing a trailing number with `separator`.
    pub fn increment_string(input: &str, separator: &str, first: usize) -> String {
        if let Some((prefix, suffix)) = input.rsplit_once(separator)
            && !suffix.is_empty()
            && suffix.chars().all(|c| c.is_ascii_digit())
            && let Ok(num) = suffix.parse::<usize>()
        {
            return format!("{prefix}{separator}{}", num + 1);
        }
        format!("{input}{separator}{first}")
    }

    /// Repeats `data` `num` times.
    pub fn repeater(data: &str, num: usize) -> String {
        data.repeat(num)
    }
}

pub fn register(helpers: &mut CiHelpers) {
    helpers.register("trim_slashes", |args| {
        Ok(CiString::trim_slashes(args.first().map(String::as_str).unwrap_or("")).to_string())
    });
    helpers.register("strip_quotes", |args| {
        Ok(CiString::strip_quotes(
            args.first().map(String::as_str).unwrap_or(""),
        ))
    });
    helpers.register("quotes_to_entities", |args| {
        Ok(CiString::quotes_to_entities(
            args.first().map(String::as_str).unwrap_or(""),
        ))
    });
    helpers.register("reduce_double_slashes", |args| {
        Ok(CiString::reduce_double_slashes(
            args.first().map(String::as_str).unwrap_or(""),
        ))
    });
    helpers.register("repeater", |args| {
        let data = args.first().map(String::as_str).unwrap_or("");
        let num = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(1);
        Ok(CiString::repeater(data, num))
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn string_helpers_match_ci3_behavior() {
        assert_eq!(CiString::trim_slashes("/foo/bar/"), "foo/bar");
        assert_eq!(
            CiString::strip_slashes("Is your name O\\'reilly?"),
            "Is your name O'reilly?"
        );
        assert_eq!(CiString::strip_quotes("a'b\"c"), "abc");
        assert_eq!(CiString::quotes_to_entities("a'b\"c"), "a&#39;b&quot;c");
        assert_eq!(
            CiString::reduce_double_slashes("https://example.com//foo///bar"),
            "https://example.com/foo/bar"
        );
        assert_eq!(CiString::reduce_multiples("a,,b,,,c,", ',', true), "a,b,c");
        assert_eq!(CiString::increment_string("file", "_", 1), "file_1");
        assert_eq!(CiString::increment_string("file_1", "_", 1), "file_2");
        assert_eq!(CiString::repeater("ab", 3), "ababab");
        assert_eq!(CiString::random_string("numeric", 8).len(), 8);
    }
}
