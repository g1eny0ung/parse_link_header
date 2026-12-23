//! A library for parsing and serializing HTTP `Link` headers ([RFC 8288](https://datatracker.ietf.org/doc/html/rfc8288)).
//!
//! ## How to use
//!
//! ### Example
//!
//! In your `Cargo.toml`, add:
//!
//! ```toml
//! [dependencies]
//! parse_link_header = "0.5"
//! ```
//!
//! Use [`parse`] for lossless RFC 8288 parsing (preserves order, duplicate `rel`s such as
//! `rel=preload`, duplicate parameters like `hreflang`, and valueless flags like `crossorigin`):
//!
//! ```rust
//! let link_header = r#"<https://example.com/app.css>; rel=preload; as=style, <https://example.com/app.js>; rel=preload; as=script; crossorigin"#;
//!
//! let links = parse_link_header::parse(link_header).unwrap();
//! assert_eq!(links.len(), 2);
//! assert_eq!(links[0].raw_uri, "https://example.com/app.css");
//! assert_eq!(links[0].param("as"), Some("style"));
//! assert!(links[1].has_param("crossorigin"));
//! ```
//!
//! ## `parse_with_rel`
//!
//! For REST API pagination where every entry has a `rel` parameter, use [`parse_with_rel`] to get
//! a `HashMap<String, Link>` (aka [`RelLinkMap`]):
//!
//! ```rust
//! let link_header = r#"<https://api.github.com/repositories/41986369/contributors?page=2>; rel="next", <https://api.github.com/repositories/41986369/contributors?page=14>; rel="last""#;
//!
//! let links = parse_link_header::parse_with_rel(link_header).unwrap();
//! assert_eq!(links.len(), 2);
//! assert_eq!(links.get("next").unwrap().raw_uri, "https://api.github.com/repositories/41986369/contributors?page=2");
//! assert_eq!(links.get("last").unwrap().raw_uri, "https://api.github.com/repositories/41986369/contributors?page=14");
//! ```
//!
//! ## Serialization
//!
//! Use [`Link::to_header_value`] for one link or [`serialize`] for a list:
//!
//! ```rust
//! use parse_link_header::{parse, serialize};
//!
//! let mut links = parse(r#"<https://example.com/a>; rel="next", <https://example.com/b>"#)?;
//! links[0].params.push(("crossorigin".into(), None));
//! let first = links[0].to_header_value()?;
//! assert_eq!(first, "<https://example.com/a>; rel=next; crossorigin");
//! assert_eq!(serialize(&links)?, format!("{first}, <https://example.com/b>"));
//! # Ok::<(), parse_link_header::Error>(())
//! ```
//!
//! ## RFC 8187 Extended Parameters
//!
//! Use [`Link::ext_param`] or [`Link::title`] to decode RFC 8187 parameters on demand:
//!
//! ```rust
//! let link_header = r#"<https://example.com/doc>; rel="next"; title*=UTF-8'en'hello%20world"#;
//! let links = parse_link_header::parse(link_header).unwrap();
//!
//! assert_eq!(links[0].title().as_deref(), Some("hello world"));
//! let ext = links[0].ext_param("title*").unwrap();
//! assert_eq!(ext.language.as_deref(), Some("en"));
//! assert_eq!(ext.value, "hello world");
//! ```
//!
//! Use [`ExtValue::encode`] to include non-ASCII text in a parameter:
//!
//! ```rust
//! let title = parse_link_header::ExtValue {
//!     charset: "UTF-8".into(),
//!     language: Some("fr".into()),
//!     value: "Café".into(),
//! };
//! let mut links = parse_link_header::parse("<https://example.com/doc>")?;
//! links[0].params.push(("title*".into(), Some(title.encode()?)));
//! assert_eq!(links[0].to_header_value()?, "<https://example.com/doc>; title*=UTF-8'fr'Caf%C3%A9");
//! # Ok::<(), parse_link_header::Error>(())
//! ```
//!
//! ## Feature: `url`
//!
//! If the `url` feature is enabled, the `uri` field in [`Link`] will be of type `url::Url` from
//! the [url crate](https://crates.io/crates/url), rather than `http::uri::Uri`.
//! This allows integration with other libraries that use the `url` crate, such as
//! [reqwest](https://crates.io/crates/reqwest).
//!
//! ```toml
//! [dependencies]
//! parse_link_header = { version = "0.5", default-features = false, features = ["url"] }
//! ```
//!
//! **NOTE:** Enabling `url` disables relative references, since `url::Url` only accepts absolute
//! URLs (with the default `http` feature, URI parsing follows `http::Uri`).

mod error;
mod ext_value;
mod parser;
mod serializer;
#[cfg(test)]
mod tests;

use std::borrow::Cow;
use std::collections::HashMap;

pub use error::{Error, ErrorKind, Result};
pub use ext_value::ExtValue;

#[cfg(all(not(feature = "http"), not(feature = "url")))]
compile_error!("At least one of the `http` or `url` features must be enabled.");

#[cfg(all(feature = "http", not(feature = "url")))]
pub(crate) use http::Uri;

#[cfg(feature = "url")]
pub(crate) use url::Url as Uri;

/// Struct to describe a single `Link:` header entry.
///
/// This stores the raw URI found in the header, as well as parsed forms of that URI (including the
/// queries) and any parameters associated with this URI.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Link {
    /// A parsed form of the URI
    pub uri: Uri,

    /// The raw text string of the URI
    pub raw_uri: String,

    /// A `HashMap` of the query part of the URI (in the form of `key=value`, or `key=""` for
    /// valueless flags)
    pub queries: HashMap<String, String>,

    /// An ordered list of `(name, value)` parameters associated with this URI.
    ///
    /// Preserves original parameter name casing, duplicate parameters (e.g. `hreflang`), and
    /// valueless parameters (`None`, e.g. `crossorigin`).
    pub params: Vec<(String, Option<String>)>,
}

impl Link {
    /// Serializes this link as an HTTP `Link` header value. See [`serialize`]
    /// for formatting and validation rules.
    pub fn to_header_value(&self) -> Result<String> {
        serializer::serialize_link(self)
    }

    /// Returns an iterator over the relation types declared in the first `rel` parameter,
    /// split on ASCII whitespace per RFC 8288 Section 3.3.
    pub fn rels(&self) -> impl Iterator<Item = &str> {
        self.param("rel")
            .into_iter()
            .flat_map(str::split_ascii_whitespace)
    }

    /// Returns the value of the first parameter matching `name` (ASCII case-insensitive).
    ///
    /// Returns `None` if no matching parameter exists or if the first match has no value, even if
    /// a later matching parameter has a value. Use [`Self::param_values`] to iterate over all
    /// valued occurrences.
    pub fn param(&self, name: &str) -> Option<&str> {
        self.params
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .and_then(|(_, v)| v.as_deref())
    }

    /// Returns an iterator over all values for parameters matching `name` (ASCII case-insensitive),
    /// skipping valueless parameters (`None`). Useful for repeatable parameters such as `hreflang`.
    pub fn param_values<'a, 'b>(&'a self, name: &'b str) -> impl Iterator<Item = &'a str> + 'b
    where
        'a: 'b,
    {
        self.params.iter().filter_map(move |(k, v)| {
            if k.eq_ignore_ascii_case(name) {
                v.as_deref()
            } else {
                None
            }
        })
    }

    /// Returns `true` if a parameter matching `name` (ASCII case-insensitive) is present,
    /// regardless of whether it has a value (useful for flag parameters such as `crossorigin`).
    pub fn has_param(&self, name: &str) -> bool {
        self.params
            .iter()
            .any(|(k, _)| k.eq_ignore_ascii_case(name))
    }

    /// Looks up a parameter matching `name` (ASCII case-insensitive) and decodes it as an
    /// RFC 8187 extended parameter value (`charset'language'value`).
    pub fn ext_param(&self, name: &str) -> Option<ExtValue> {
        self.param(name).and_then(ExtValue::parse)
    }

    /// Returns the link's title: uses `title*` when [`ExtValue::parse`] succeeds, otherwise falls
    /// back to `title`.
    ///
    /// Because [`ExtValue::parse`] preserves language tags verbatim without BCP 47 validation,
    /// non-standard tags such as `en_US` do not trigger fallback to `title`.
    pub fn title(&self) -> Option<Cow<'_, str>> {
        if let Some(ext) = self.ext_param("title*") {
            return Some(Cow::Owned(ext.value));
        }
        self.param("title").map(Cow::Borrowed)
    }
}

type Rel = String;

/// Type alias for the parsed data returned as a `HashMap` where the `rel` parameter is required to
/// be present.
pub type RelLinkMap = HashMap<Rel, Link>;

/// Parse a `Link` header into a lossless list of [`Link`] entries, preserving order, duplicate
/// `rel`s, duplicate parameters, and valueless parameters.
pub fn parse(link_header: &str) -> Result<Vec<Link>> {
    parser::parse_links(link_header)
}

/// Serializes links in order as a comma-separated HTTP `Link` header value.
/// An empty slice yields an empty string.
///
/// Uses [`Link::raw_uri`] and [`Link::params`] verbatim except for quoting and
/// escaping parameter values as needed. Changes to [`Link::uri`] or [`Link::queries`]
/// do not affect the output.
///
/// Returns [`ErrorKind::InvalidURI`] for an invalid URI, [`ErrorKind::MalformedParam`]
/// for invalid names or ordinary values outside printable ASCII and tab, and
/// [`ErrorKind::InvalidExtValue`] for malformed extended parameters. Values for
/// names ending in `*` must already be encoded (see [`ExtValue::encode`]).
pub fn serialize(links: &[Link]) -> Result<String> {
    serializer::serialize_links(links)
}

/// Parse a `Link` header into a [`RelLinkMap`].
///
/// Takes a `&str` which is the value of the HTTP `Link:` header, attempts to parse it, and returns
/// a `Result<RelLinkMap>` mapping each relation type to its [`Link`] entry.
///
/// Returns [`ErrorKind::MissingRel`] if any entry lacks a `rel` parameter value.
///
/// - Multi-value `rel` parameters are split on whitespace (e.g. `rel="next prefetch"` is indexed
///   under both `"next"` and `"prefetch"`).
/// - Map keys preserve original casing (e.g. `rel=Next` is stored under `"Next"`, not `"next"`).
/// - If multiple links share the same key, later entries overwrite earlier ones. Use [`parse`] if
///   you need to keep all links.
pub fn parse_with_rel(link_header: &str) -> Result<RelLinkMap> {
    let links = parse(link_header)?;
    let mut map = HashMap::with_capacity(links.len());

    for link in links {
        let mut rels: Vec<&str> = link.rels().collect();
        if rels.len() > 1 {
            rels.sort_unstable();
            rels.dedup();
        }
        let mut owned_rels: Vec<String> = rels.into_iter().map(str::to_owned).collect();
        let last = owned_rels.pop().ok_or(Error(ErrorKind::MissingRel))?;

        for rel in owned_rels {
            map.insert(rel, link.clone());
        }
        map.insert(last, link);
    }

    Ok(map)
}
