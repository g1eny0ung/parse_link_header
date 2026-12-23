use std::fmt::Write;

use crate::{parser::is_tchar, Error, ErrorKind};

/// A decoded RFC 8187 extended parameter value (`charset'language'value`).
///
/// Extended parameters (such as `title*`) allow non-ASCII characters and optional language tags
/// in HTTP header fields, e.g. `title*=UTF-8'en'hello%20world`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExtValue {
    /// The character encoding name (for example, `"UTF-8"` or `"ISO-8859-1"`).
    pub charset: String,

    /// Optional language tag returned verbatim (for example, `Some("en")` or `None`).
    ///
    /// Note that this library does not validate BCP 47 syntax on the language tag.
    pub language: Option<String>,

    /// The percent-decoded parameter value.
    pub value: String,
}

impl ExtValue {
    /// Parses an RFC 8187 `ext-value` string (`charset "'" [ language ] "'" value-chars`).
    ///
    /// Supports `UTF-8` and `ISO-8859-1` character sets (case-insensitive) and validates
    /// `value-chars` (`attr-char` and `%XX` percent-encoding) per RFC 8187 Section 3.2.1.
    ///
    /// The optional `language` segment is returned verbatim without BCP 47 syntax validation
    /// (so non-standard tags such as `en_US` are accepted and do not trigger [`crate::Link::title`]
    /// fallback). Returns `None` if the three-part structure is missing, `charset` is empty or
    /// unsupported, `value-chars` contains disallowed characters or invalid percent-encoding, or
    /// the decoded bytes are not valid UTF-8 when `charset` is `UTF-8`.
    pub fn parse(input: &str) -> Option<Self> {
        let (charset, rest) = input.split_once('\'')?;
        let (lang, encoded) = rest.split_once('\'')?;

        if charset.is_empty() {
            return None;
        }

        let bytes = percent_decode(encoded)?;
        let value = if charset.eq_ignore_ascii_case("utf-8") {
            String::from_utf8(bytes).ok()?
        } else if charset.eq_ignore_ascii_case("iso-8859-1") {
            bytes.into_iter().map(char::from).collect()
        } else {
            return None;
        };

        let language = if lang.is_empty() {
            None
        } else {
            Some(lang.to_string())
        };

        Some(Self {
            charset: charset.to_string(),
            language,
            value,
        })
    }

    /// Encodes this value for an extended parameter such as `title*`.
    ///
    /// Returns [`ErrorKind::InvalidExtValue`] for unsupported charsets, characters
    /// outside ISO-8859-1 when using that charset, or a language that is empty,
    /// contains an apostrophe, or is not an HTTP token.
    pub fn encode(&self) -> crate::Result<String> {
        let invalid = Error(ErrorKind::InvalidExtValue);
        let utf8 = self.charset.eq_ignore_ascii_case("UTF-8");
        if !utf8 && !self.charset.eq_ignore_ascii_case("ISO-8859-1") {
            return Err(invalid);
        }

        let lang = match self.language.as_deref() {
            None => "",
            Some(s) if !s.is_empty() && s.chars().all(|c| is_tchar(c) && c != '\'') => s,
            Some(_) => return Err(invalid),
        };

        let mut out = format!("{}'{lang}'", self.charset);
        let mut push_byte = |b: u8| {
            if is_attr_char(b) {
                out.push(char::from(b));
            } else {
                write!(out, "%{b:02X}").expect("writing to a String cannot fail");
            }
        };

        if utf8 {
            for b in self.value.bytes() {
                push_byte(b);
            }
        } else {
            for ch in self.value.chars() {
                push_byte(u8::try_from(ch).map_err(|_| invalid)?);
            }
        }
        Ok(out)
    }
}

fn percent_decode(input: &str) -> Option<Vec<u8>> {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;

    while i < bytes.len() {
        if bytes[i] == b'%' {
            if i + 2 >= bytes.len() {
                return None;
            }
            let hi = decode_hex(bytes[i + 1])?;
            let lo = decode_hex(bytes[i + 2])?;
            out.push((hi << 4) | lo);
            i += 3;
        } else if is_attr_char(bytes[i]) {
            out.push(bytes[i]);
            i += 1;
        } else {
            return None;
        }
    }

    Some(out)
}

/// Returns true if `b` is a valid RFC 8187 Section 3.2.1 `attr-char`
/// (`token` excluding `*`, `'`, and `%`).
pub(crate) fn is_attr_char(b: u8) -> bool {
    b.is_ascii_alphanumeric()
        || matches!(
            b,
            b'!' | b'#' | b'$' | b'&' | b'+' | b'-' | b'.' | b'^' | b'_' | b'`' | b'|' | b'~'
        )
}

fn decode_hex(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}
