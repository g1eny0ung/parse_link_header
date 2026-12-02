//! A library for parsing HTTP Link header.
//!
//! ## How to use
//!
//! ### Note for version 0.1.x
//!
//! The version 0.1 can't correctly handle the `relative ref` which described in <https://tools.ietf.org/html/rfc3986#section-4.1>
//!
//! The parsed value of version 0.1 refers to the return value of <https://github.com/thlorenz/parse-link-header>, which is a `HashMap` with the same structure.
//!
//! **So if you want to parse `relative ref`, please use version `>=0.2`.**
//!
//! **Or if you don't care about `relative ref` and want a simple `HashMap<String, HashMap<String, String>>` result, you can use version `0.1`.**
//!
//! ### Example
//!
//! In your `Cargo.toml`, add:
//!
//! ```toml
//! [dependencies]
//! parse_link_header = "0.4"
//! ```
//!
//! Then:
//!
//! ```rust
//! let link_header = r#"<https://api.github.com/repositories/41986369/contributors?page=2>; rel="next", <https://api.github.com/repositories/41986369/contributors?page=14>; rel="last""#;
//!
//! let res = parse_link_header::parse(link_header);
//! assert!(res.is_ok());
//!
//! let val = res.unwrap();
//! assert_eq!(val.len(), 2);
//! assert_eq!(val.get(&Some("next".to_string())).unwrap().raw_uri, "https://api.github.com/repositories/41986369/contributors?page=2");
//! assert_eq!(val.get(&Some("last".to_string())).unwrap().raw_uri, "https://api.github.com/repositories/41986369/contributors?page=14");
//! ```
//!
//! The parsed value is a `Result<HashMap<Option<Rel>, Link>, Error>` (aka a
//! [`LinkMap`]), which `Rel` and `Link` is:
//!
//! ```rust
//! use std::collections::HashMap;
//!
//! #[cfg(not(feature = "url"))]
//! use http::Uri;
//!
//! #[cfg(feature = "url")]
//! use url::Url as Uri;
//!
//! #[derive(Debug, PartialEq)]
//! pub struct Link {
//!     pub uri: Uri,
//!     pub raw_uri: String,
//!     pub queries: HashMap<String, String>,
//!     pub params: HashMap<String, String>,
//! }
//!
//! type Rel = String;
//! ```
//!
//! Note that according to <https://tools.ietf.org/html/rfc8288#section-3.3> (October 2017),
//! **the rel parameter must be present**. That's why the key of `HashMap<Option<Rel>, Link>` is `Option<Rel>`.
//! So if you find that the key is `None`, check if you specified the `rel` type.
//!
//! ## parse_with_rel
//!
//! > Version >= 0.3.0
//!
//! Alternatively, use the `parse_with_rel()` function to get a `HashMap<String, Link>` (aka a [`RelLinkMap`]), as in:
//!
//! ```rust
//! let link_header = r#"<https://api.github.com/repositories/41986369/contributors?page=2>; rel="next", <https://api.github.com/repositories/41986369/contributors?page=14>; rel="last""#;
//!
//! let res = parse_link_header::parse_with_rel(link_header);
//! assert!(res.is_ok());
//!
//! let val = res.unwrap();
//! assert_eq!(val.len(), 2);
//! assert_eq!(val.get("next").unwrap().raw_uri, "https://api.github.com/repositories/41986369/contributors?page=2");
//! assert_eq!(val.get("last").unwrap().raw_uri, "https://api.github.com/repositories/41986369/contributors?page=14");
//! ```
//!
//! You can use this function if you ensure that the `rel` parameter is present in the header.
//!
//! ## Feature: `url`
//!
//! > Version >= 0.3.0
//!
//! If the `url` feature is enabled, the `uri` field in struct [`parse_link_header::Link`](struct.Link.html) will be
//! of type `url::Url` from the [url crate](https://crates.io/crates/url), rather than the `http::uri::Uri` it normally is.
//! This allows integration with other libraries that use the url crate, such as [reqwest](https://crates.io/crates/reqwest).
//!
//! ```toml
//! [dependencies]
//! parse_link_header = { version = "0.4", default-features = false, features = ["url"] }
//! ```
//!
//! **NOTE:** This implicitly disabled support for relative refs, as URLs do not support relative refs (whereas URIs do).

#![allow(clippy::derive_partial_eq_without_eq)]
use std::collections::HashMap;
use std::fmt;

#[cfg(all(not(feature = "http"), not(feature = "url")))]
compile_error!("At least one of the `http` or `url` features must be enabled.");

#[cfg(all(feature = "http", not(feature = "url")))]
use http::Uri;

#[cfg(feature = "url")]
use url::Url as Uri;

/// A `Result` alias where the `Err` case is [`parse_link_header::Error`].
///
/// [`parse_link_header::Error`]: struct.Error.html
pub type Result<T> = std::result::Result<T, Error>;

/// An error encountered when attempting to parse a `Link:` HTTP header.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Error(ErrorKind);

/// Enum to indicate the type of error encountered.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum ErrorKind {
    /// Internal error of the type that should never happen
    InternalError,

    /// Failure to parse link value into URI
    InvalidURI,

    /// Malformed parameters
    MalformedParam,

    /// Malformed URI query
    MalformedQuery,

    /// Missing `rel` parameter when required
    MissingRel,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0 {
            ErrorKind::InternalError => write!(f, "internal parser error"),
            ErrorKind::InvalidURI => write!(f, "unable to parse URI component"),
            ErrorKind::MalformedParam => write!(f, "malformed parameter list"),
            ErrorKind::MalformedQuery => write!(f, "malformed URI query"),
            ErrorKind::MissingRel => write!(f, "missing 'rel' parameter"),
        }
    }
}

impl std::error::Error for Error {}

impl From<&Error> for Error {
    /// Create a new Error object from a borrowed immutable reference.
    fn from(x: &Error) -> Self {
        Error(x.0)
    }
}

/// Struct to describe a single `Link:` header entry.
///
/// This stores the raw URI found in the header, as well as parsed forms of that URI (including the
/// queries) and any parameters associated with this URI.
#[derive(Debug, PartialEq)]
pub struct Link {
    /// A parsed form of the URI
    pub uri: Uri,

    /// The raw text string of the URI
    pub raw_uri: String,

    /// A `HashMap` of the query part of the URI (in the form of key=value)
    pub queries: HashMap<String, String>,

    /// A `HashMap` of the parameters associated with this URI. The most common is `rel`,
    /// indicating the relationship between the current HTTP data being fetched and the URI in this
    /// `Link:` header.
    pub params: HashMap<String, String>,
}

type Rel = String;

/// Type alias for the parsed data returned as a `HashMap` with a key of `Option<Rel>`.
///
/// This is different from [`RelLinkMap`] which has a key of `Rel`.
pub type LinkMap = HashMap<Option<Rel>, Link>;

/// Type alias for the parsed data returned as a `HashMap` where the `rel` parameter is required to
/// be present.
///
/// This is different from the [`LinkMap`] which has a key of `Option<Rel>`.
pub type RelLinkMap = HashMap<Rel, Link>;

/// Parse link header into a [`RelLinkMap`].
///
/// Takes a `&str` which is the value of the HTTP `Link:` header, attempts to parse it, and returns
/// a `Result<RelLinkMap>` which represents the mapping between the relationship and the link entry.
pub fn parse_with_rel(link_header: &str) -> Result<RelLinkMap> {
    parse_with(link_header, |x| x.ok_or(Error(ErrorKind::MissingRel)))
}

/// Parse link header into a [`LinkMap`].
///
/// Takes a `&str` which is the value of the HTTP `Link:` header, attempts to parse it, and returns
/// a `Result<LinkMap>` which represents the mapping between the relationship and the link entry.
pub fn parse(link_header: &str) -> Result<LinkMap> {
    parse_with(link_header, Ok)
}

/// Returns true if `c` is a valid HTTP token character (`tchar`) per RFC 7230 Section 3.2.6.
fn is_tchar(c: char) -> bool {
    c.is_ascii_alphanumeric()
        || matches!(
            c,
            '!' | '#'
                | '$'
                | '%'
                | '&'
                | '\''
                | '*'
                | '+'
                | '-'
                | '.'
                | '^'
                | '_'
                | '`'
                | '|'
                | '~'
        )
}

/// Zero-dependency scanner for HTTP `Link` header values (RFC 8288).
struct Parser<'a> {
    input: &'a str,
    pos: usize,
}

impl<'a> Parser<'a> {
    fn new(input: &'a str) -> Self {
        Self { input, pos: 0 }
    }

    fn rest(&self) -> &'a str {
        &self.input[self.pos..]
    }

    fn is_eof(&self) -> bool {
        self.pos >= self.input.len()
    }

    fn peek(&self) -> Option<char> {
        self.rest().chars().next()
    }

    fn next_char(&mut self) -> Option<char> {
        let ch = self.peek()?;
        self.pos += ch.len_utf8();
        Some(ch)
    }

    fn skip_ws(&mut self) {
        while let Some(ch) = self.peek() {
            if ch.is_whitespace() {
                self.pos += ch.len_utf8();
            } else {
                break;
            }
        }
    }

    fn parse_uri_ref(&mut self) -> Result<String> {
        if self.next_char() != Some('<') {
            return Err(Error(ErrorKind::InvalidURI));
        }

        let start = self.pos;
        let offset = self.rest().find('>').ok_or(Error(ErrorKind::InvalidURI))?;
        let raw_uri = self.input[start..start + offset].trim().to_string();
        self.pos = start + offset + 1;
        Ok(raw_uri)
    }

    fn parse_param_name(&mut self) -> Result<&'a str> {
        let start = self.pos;
        while let Some(ch) = self.peek() {
            if is_tchar(ch) {
                self.pos += ch.len_utf8();
            } else {
                break;
            }
        }
        if self.pos == start {
            return Err(Error(ErrorKind::MalformedParam));
        }
        Ok(&self.input[start..self.pos])
    }

    fn parse_quoted_string(&mut self) -> Result<String> {
        if self.next_char() != Some('"') {
            return Err(Error(ErrorKind::MalformedParam));
        }

        let mut value = String::new();
        while let Some(ch) = self.next_char() {
            match ch {
                '"' => return Ok(value),
                '\\' => match self.next_char() {
                    Some(escaped) => value.push(escaped),
                    None => return Err(Error(ErrorKind::MalformedParam)),
                },
                _ => value.push(ch),
            }
        }

        Err(Error(ErrorKind::MalformedParam))
    }

    fn parse_unquoted_value(&mut self) -> Result<String> {
        let start = self.pos;
        while let Some(ch) = self.peek() {
            if ch == ';' || ch == ',' || ch.is_whitespace() {
                break;
            }
            if ch == '"' {
                return Err(Error(ErrorKind::MalformedParam));
            }
            self.pos += ch.len_utf8();
        }
        if self.pos == start {
            return Err(Error(ErrorKind::MalformedParam));
        }
        Ok(self.input[start..self.pos].to_string())
    }
}

/// Generic parser function.
///
/// Does the actual parsing work, and then uses make_key() to process the HashMap key into the
/// desired type.
fn parse_with<K, F>(link_header: &str, make_key: F) -> Result<HashMap<K, Link>>
where
    K: Eq + std::hash::Hash,
    F: Fn(Option<String>) -> Result<K>,
{
    let mut result = HashMap::new();
    let mut parser = Parser::new(link_header);

    loop {
        parser.skip_ws();
        // RFC 7230 #rule: ignore empty list elements separated by commas
        while parser.peek() == Some(',') {
            parser.next_char();
            parser.skip_ws();
        }
        if parser.is_eof() {
            break;
        }

        let raw_uri = parser.parse_uri_ref()?;
        let uri: Uri = raw_uri.parse().or(Err(Error(ErrorKind::InvalidURI)))?;

        let mut queries = HashMap::new();
        if let Some(query) = uri
            .query()
            // skip leading ampersand
            .map(|query| query.trim_start_matches('&'))
        {
            // split each query and extract as (key, value) pairs
            for q in query.split('&') {
                let (key, val) = q.split_once('=').ok_or(Error(ErrorKind::MalformedQuery))?;

                queries.insert(key.to_string(), val.to_string());
            }
        }

        let mut params = HashMap::new();
        let mut rel: Option<String> = None;

        // parse zero or more `; key=value` parameters until `,` or EOF
        loop {
            parser.skip_ws();
            match parser.peek() {
                None => break,
                Some(',') => {
                    parser.next_char();
                    break;
                }
                Some(';') => {
                    parser.next_char();
                    parser.skip_ws();

                    let key = parser.parse_param_name()?;
                    parser.skip_ws();
                    if parser.next_char() != Some('=') {
                        return Err(Error(ErrorKind::MalformedParam));
                    }
                    parser.skip_ws();

                    let val = if parser.peek() == Some('"') {
                        parser.parse_quoted_string()?
                    } else {
                        parser.parse_unquoted_value()?
                    };

                    if key.eq_ignore_ascii_case("rel") && rel.is_none() {
                        rel = Some(val.clone());
                    }
                    params.insert(key.to_string(), val);
                }
                Some(_) => return Err(Error(ErrorKind::MalformedParam)),
            }
        }

        result.insert(
            make_key(rel)?,
            Link {
                uri,
                raw_uri,
                queries,
                params,
            },
        );
    }

    Ok(result)
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    #[test]
    fn parse_link_header_works() {
        let link_header = r#"<https://api.github.com/repositories/41986369/contributors?page=2>; rel="next", <https://api.github.com/repositories/41986369/contributors?page=14>; rel="last""#;
        let mut expected = HashMap::new();

        expected.insert(
            Some("next".to_string()),
            Link {
                uri: "https://api.github.com/repositories/41986369/contributors?page=2"
                    .parse()
                    .unwrap(),
                raw_uri: "https://api.github.com/repositories/41986369/contributors?page=2"
                    .to_string(),
                queries: [("page".to_string(), "2".to_string())]
                    .iter()
                    .cloned()
                    .collect(),
                params: [("rel".to_string(), "next".to_string())]
                    .iter()
                    .cloned()
                    .collect(),
            },
        );
        expected.insert(
            Some("last".to_string()),
            Link {
                uri: "https://api.github.com/repositories/41986369/contributors?page=14"
                    .parse()
                    .unwrap(),
                raw_uri: "https://api.github.com/repositories/41986369/contributors?page=14"
                    .to_string(),
                queries: [("page".to_string(), "14".to_string())]
                    .iter()
                    .cloned()
                    .collect(),
                params: [("rel".to_string(), "last".to_string())]
                    .iter()
                    .cloned()
                    .collect(),
            },
        );

        let parsed = parse(link_header).unwrap();

        assert_eq!(expected, parsed);

        #[cfg(not(feature = "url"))]
        {
            let mut rel_link_expected = HashMap::new();

            rel_link_expected.insert(
                Some("foo/bar".to_string()),
                Link {
                    uri: "/foo/bar".parse().unwrap(),
                    raw_uri: "/foo/bar".to_string(),
                    queries: HashMap::new(),
                    params: [("rel".to_string(), "foo/bar".to_string())]
                        .iter()
                        .cloned()
                        .collect(),
                },
            );

            let rel_link_parsed = parse(r#"</foo/bar>; rel="foo/bar""#).unwrap();

            assert_eq!(rel_link_expected, rel_link_parsed);
        }
    }

    #[test]
    fn parse_with_rel_works() {
        let link_header = r#"<https://api.github.com/repositories/41986369/contributors?page=2>; rel="next", <https://api.github.com/repositories/41986369/contributors?page=14>; rel="last""#;
        let mut expected = HashMap::new();

        expected.insert(
            "next".to_string(),
            Link {
                uri: "https://api.github.com/repositories/41986369/contributors?page=2"
                    .parse()
                    .unwrap(),
                raw_uri: "https://api.github.com/repositories/41986369/contributors?page=2"
                    .to_string(),
                queries: [("page".to_string(), "2".to_string())]
                    .iter()
                    .cloned()
                    .collect(),
                params: [("rel".to_string(), "next".to_string())]
                    .iter()
                    .cloned()
                    .collect(),
            },
        );
        expected.insert(
            "last".to_string(),
            Link {
                uri: "https://api.github.com/repositories/41986369/contributors?page=14"
                    .parse()
                    .unwrap(),
                raw_uri: "https://api.github.com/repositories/41986369/contributors?page=14"
                    .to_string(),
                queries: [("page".to_string(), "14".to_string())]
                    .iter()
                    .cloned()
                    .collect(),
                params: [("rel".to_string(), "last".to_string())]
                    .iter()
                    .cloned()
                    .collect(),
            },
        );

        let parsed = parse_with_rel(link_header).unwrap();

        assert_eq!(expected, parsed);

        #[cfg(not(feature = "url"))]
        {
            let mut rel_link_expected = HashMap::new();

            rel_link_expected.insert(
                "foo/bar".to_string(),
                Link {
                    uri: "/foo/bar".parse().unwrap(),
                    raw_uri: "/foo/bar".to_string(),
                    queries: HashMap::new(),
                    params: [("rel".to_string(), "foo/bar".to_string())]
                        .iter()
                        .cloned()
                        .collect(),
                },
            );

            let rel_link_parsed = parse_with_rel(r#"</foo/bar>; rel="foo/bar""#).unwrap();

            assert_eq!(rel_link_expected, rel_link_parsed);
        }
    }

    #[test]
    fn parse_link_header_should_err() {
        assert_eq!(parse("<>"), Err(Error(ErrorKind::InvalidURI)));
    }

    #[test]
    fn parse_with_rel_should_err() {
        assert_eq!(
            parse_with_rel(r#"<http://local.host/foo/bar>; type="foo/bar""#),
            Err(Error(ErrorKind::MissingRel))
        );
    }

    #[test]
    fn sentry_paginating_results() {
        let link_header = r#"<https://sentry.io/api/0/projects/1/groups/?&cursor=1420837590:0:1>; rel="previous"; results="false", <https://sentry.io/api/0/projects/1/groups/?&cursor=1420837533:0:0>; rel="next"; results="true""#;
        let mut expected = HashMap::new();

        expected.insert(
            Some("previous".to_string()),
            Link {
                uri: "https://sentry.io/api/0/projects/1/groups/?&cursor=1420837590:0:1"
                    .parse()
                    .unwrap(),
                raw_uri: "https://sentry.io/api/0/projects/1/groups/?&cursor=1420837590:0:1"
                    .to_string(),
                queries: [("cursor".to_string(), "1420837590:0:1".to_string())]
                    .iter()
                    .cloned()
                    .collect(),
                params: [
                    ("rel".to_string(), "previous".to_string()),
                    ("results".to_string(), "false".to_string()),
                ]
                .iter()
                .cloned()
                .collect(),
            },
        );

        expected.insert(
            Some("next".to_string()),
            Link {
                uri: "https://sentry.io/api/0/projects/1/groups/?&cursor=1420837533:0:0"
                    .parse()
                    .unwrap(),
                raw_uri: "https://sentry.io/api/0/projects/1/groups/?&cursor=1420837533:0:0"
                    .to_string(),
                queries: [("cursor".to_string(), "1420837533:0:0".to_string())]
                    .iter()
                    .cloned()
                    .collect(),
                params: [
                    ("rel".to_string(), "next".to_string()),
                    ("results".to_string(), "true".to_string()),
                ]
                .iter()
                .cloned()
                .collect(),
            },
        );

        let parsed = parse(link_header).unwrap();

        assert_eq!(expected, parsed);
    }

    #[test]
    fn test_error_display() {
        assert_eq!(
            format!("{}", Error(ErrorKind::InternalError)),
            "internal parser error"
        );

        assert_eq!(
            format!("{}", Error(ErrorKind::InvalidURI)),
            "unable to parse URI component"
        );

        assert_eq!(
            format!("{}", Error(ErrorKind::MalformedParam)),
            "malformed parameter list"
        );

        assert_eq!(
            format!("{}", Error(ErrorKind::MalformedQuery)),
            "malformed URI query"
        );

        assert_eq!(
            format!("{}", Error(ErrorKind::MissingRel)),
            "missing 'rel' parameter"
        );
    }

    #[test]
    fn test_error_from() {
        let e1 = Error(ErrorKind::InternalError);
        let e2 = Error::from(&e1);

        assert_eq!(e1, e2);
    }

    #[test]
    fn quoted_string_with_commas_semicolons_spaces_and_escapes() {
        let link_header = concat!(
            r#"<https://example.com/1>; rel="next"; title="a, b; c=d <e> \"quoted\" \\ slash", "#,
            r#"<https://example.com/2>; rel="last"; title="""#
        );

        let parsed = parse_with_rel(link_header).unwrap();
        assert_eq!(parsed.len(), 2);

        let next = parsed.get("next").unwrap();
        assert_eq!(next.raw_uri, "https://example.com/1");
        assert_eq!(
            next.params.get("title").map(String::as_str),
            Some(r#"a, b; c=d <e> "quoted" \ slash"#)
        );

        let last = parsed.get("last").unwrap();
        assert_eq!(last.raw_uri, "https://example.com/2");
        assert_eq!(last.params.get("title").map(String::as_str), Some(""));
    }

    #[test]
    fn unquoted_token_params_and_whitespace() {
        let link_header = "  <https://example.com/1> ; rel = next ; title = page2 , <https://example.com/2>; rel=last  ";
        let parsed = parse_with_rel(link_header).unwrap();

        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed.get("next").unwrap().raw_uri, "https://example.com/1");
        assert_eq!(
            parsed
                .get("next")
                .unwrap()
                .params
                .get("title")
                .map(String::as_str),
            Some("page2")
        );
        assert_eq!(parsed.get("last").unwrap().raw_uri, "https://example.com/2");
    }

    #[test]
    fn case_insensitive_rel_preserves_param_key_case() {
        let link_header = r#"<https://example.com/1>; REL="next"; Title="Hello World""#;
        let parsed = parse_with_rel(link_header).unwrap();

        let next = parsed.get("next").unwrap();
        assert_eq!(next.params.get("REL").map(String::as_str), Some("next"));
        assert_eq!(
            next.params.get("Title").map(String::as_str),
            Some("Hello World")
        );
    }

    #[test]
    fn duplicate_rel_uses_first_occurrence() {
        let link_header = r#"<https://example.com/1>; rel="first"; rel="second""#;
        let parsed = parse_with_rel(link_header).unwrap();

        assert!(parsed.contains_key("first"));
        assert!(!parsed.contains_key("second"));
    }

    #[test]
    fn empty_input_and_empty_list_elements() {
        assert!(parse("").unwrap().is_empty());
        assert!(parse("   ").unwrap().is_empty());
        assert!(parse(", ,").unwrap().is_empty());

        let parsed = parse_with_rel(
            r#", <https://example.com/1>; rel="next", , <https://example.com/2>; rel="last", "#,
        )
        .unwrap();
        assert_eq!(parsed.len(), 2);
        assert!(parsed.contains_key("next"));
        assert!(parsed.contains_key("last"));
    }

    #[test]
    fn malformed_inputs_return_errors_without_panicking() {
        // Invalid URI framing
        assert_eq!(
            parse("https://example.com; rel=\"next\""),
            Err(Error(ErrorKind::InvalidURI))
        );
        assert_eq!(
            parse("<https://example.com"),
            Err(Error(ErrorKind::InvalidURI))
        );

        // Quoted parameter name (Issue #16 original example)
        assert_eq!(
            parse(r#"<https://example.com/1>; "one,two"="next""#),
            Err(Error(ErrorKind::MalformedParam))
        );

        // Unclosed quote and dangling escape
        assert_eq!(
            parse(r#"<https://example.com/1>; title="unterminated"#),
            Err(Error(ErrorKind::MalformedParam))
        );
        assert_eq!(
            parse(r#"<https://example.com/1>; title="trailing\"#),
            Err(Error(ErrorKind::MalformedParam))
        );

        // Valueless param, trailing semicolon, empty unquoted value, junk after quote
        assert_eq!(
            parse(r#"<https://example.com/1>; rel="next"; crossorigin"#),
            Err(Error(ErrorKind::MalformedParam))
        );
        assert_eq!(
            parse(r#"<https://example.com/1>; rel="next";"#),
            Err(Error(ErrorKind::MalformedParam))
        );
        assert_eq!(
            parse(r#"<https://example.com/1>; rel="#),
            Err(Error(ErrorKind::MalformedParam))
        );
        assert_eq!(
            parse(r#"<https://example.com/1>; rel="next"junk"#),
            Err(Error(ErrorKind::MalformedParam))
        );

        // Malformed query
        assert_eq!(
            parse(r#"<https://example.com/1?badquery>; rel="next""#),
            Err(Error(ErrorKind::MalformedQuery))
        );
    }
}
