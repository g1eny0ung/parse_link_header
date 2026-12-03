# parse_link_header

[![Rust](https://github.com/g1eny0ung/parse_link_header/actions/workflows/rust.yml/badge.svg)](https://github.com/g1eny0ung/parse_link_header/actions/workflows/rust.yml)
[![codecov](https://codecov.io/gh/g1eny0ung/parse_link_header/branch/master/graph/badge.svg?token=ZEDQWONIIZ)](https://codecov.io/gh/g1eny0ung/parse_link_header)
![Crates.io](https://img.shields.io/crates/v/parse_link_header)
![Crates.io](https://img.shields.io/crates/l/parse_link_header)

A lightweight library for parsing HTTP `Link` headers ([RFC 8288](https://datatracker.ietf.org/doc/html/rfc8288)).

<!-- toc -->

- [Migrating from 0.4.x to 0.5.0](#migrating-from-04x-to-050)
- [How to use](#how-to-use)
  - [Example (`parse`)](#example-parse)
  - [`parse_with_rel`](#parse_with_rel)
  - [RFC 8187 extended parameters](#rfc-8187-extended-parameters)
- [Feature: `url`](#feature-url)
- [How to contribute](#how-to-contribute)
- [License](#license)

<!-- tocstop -->

## Migrating from 0.4.x to 0.5.0

- `parse()` now returns `Result<Vec<Link>>` instead of `Result<HashMap<Option<Rel>, Link>>` (`LinkMap` was removed). If you only need a `rel`-keyed map for pagination, use `parse_with_rel()`.
- `Link.params` changed from `HashMap<String, String>` to `Vec<(String, Option<String>)>`. Use `link.param("key")`, `link.param_values("key")`, and `link.has_param("key")` for convenient case-insensitive access.
- `Error` now exposes `Error::kind()`, and `ErrorKind` is marked `#[non_exhaustive]`. `ErrorKind::InternalError`, `ErrorKind::MalformedQuery`, and `From<&Error>` were removed.

## How to use

In your `Cargo.toml`, add:

```toml
[dependencies]
parse_link_header = "0.5"
```

### Example (`parse`)

`parse()` returns a lossless `Result<Vec<Link>, Error>`, preserving entry order, duplicate `rel`s (such as `103 Early Hints` with multiple `rel=preload`), duplicate parameters (`hreflang`), and valueless flag parameters (`crossorigin`):

```rust
let link_header = r#"<https://example.com/app.css>; rel=preload; as=style, <https://example.com/app.js>; rel=preload; as=script; crossorigin"#;

let links = parse_link_header::parse(link_header).unwrap();
assert_eq!(links.len(), 2);
assert_eq!(links[0].raw_uri, "https://example.com/app.css");
assert_eq!(links[0].param("as"), Some("style"));
assert!(links[1].has_param("crossorigin"));
```

Each entry is a [`Link`](https://docs.rs/parse_link_header/latest/parse_link_header/struct.Link.html):

```rust
use std::collections::HashMap;

#[cfg(not(feature = "url"))]
use http::Uri;

#[cfg(feature = "url")]
use url::Url as Uri;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Link {
    pub uri: Uri,
    pub raw_uri: String,
    pub queries: HashMap<String, String>,
    pub params: Vec<(String, Option<String>)>,
}
```

Helper methods on `Link` perform ASCII case-insensitive parameter lookup:

- `link.rels()` — iterates over whitespace-separated relation types from the first `rel` parameter.
- `link.param("as")` — gets the first value of a parameter.
- `link.param_values("hreflang")` — iterates over all values of a repeatable parameter.
- `link.has_param("crossorigin")` — checks whether a parameter (including valueless flags) is present.
- `link.ext_param("title*")` / `link.title()` — decodes RFC 8187 extended parameters on demand (`title()` uses `title*` when decoding succeeds, otherwise falls back to `title`; language tags are preserved verbatim without BCP 47 validation).

### `parse_with_rel`

For REST API pagination where every entry has a `rel` parameter, use `parse_with_rel()` to get a `HashMap<String, Link>` (aka [`RelLinkMap`](https://docs.rs/parse_link_header/latest/parse_link_header/type.RelLinkMap.html)):

```rust
let link_header = r#"<https://api.github.com/repositories/41986369/contributors?page=2>; rel="next", <https://api.github.com/repositories/41986369/contributors?page=14>; rel="last""#;

let links = parse_link_header::parse_with_rel(link_header).unwrap();
assert_eq!(links.len(), 2);
assert_eq!(links.get("next").unwrap().raw_uri, "https://api.github.com/repositories/41986369/contributors?page=2");
assert_eq!(links.get("last").unwrap().raw_uri, "https://api.github.com/repositories/41986369/contributors?page=14");
```

Note:

- Multi-value `rel` parameters are split on whitespace (e.g. `rel="next prefetch"` is indexed under both `"next"` and `"prefetch"`).
- Keys preserve their original casing (e.g. `rel=Next` is stored under `"Next"`, not `"next"`).
- If multiple links share the same key, later entries overwrite earlier ones. Use `parse()` if you need to keep all links.

### RFC 8187 extended parameters

```rust
let link_header = r#"<https://example.com/doc>; rel="next"; title*=UTF-8'en'hello%20world"#;
let links = parse_link_header::parse(link_header).unwrap();

assert_eq!(links[0].title().as_deref(), Some("hello world"));
let ext = links[0].ext_param("title*").unwrap();
assert_eq!(ext.language.as_deref(), Some("en"));
assert_eq!(ext.value, "hello world");
```

## Feature: `url`

If the `url` feature is enabled, the `uri` field in struct [`parse_link_header::Link`](https://docs.rs/parse_link_header/latest/parse_link_header/struct.Link.html) will be
of type `url::Url` from the [url crate](https://crates.io/crates/url), rather than the `http::uri::Uri` it normally is.
This allows integration with other libraries that use the url crate, such as [reqwest](https://crates.io/crates/reqwest).

```toml
[dependencies]
parse_link_header = { version = "0.5", default-features = false, features = ["url"] }
```

**NOTE:** Enabling `url` disables relative references altogether. With the default `http` feature, `http::Uri` supports origin-form relative paths starting with `/` (such as `/page/2`), while non-leading-slash relative references (such as `page/2` or `?page=2`) return `ErrorKind::InvalidURI`.

## How to contribute

Pull a request or open an issue to describe your changes or problems.

## License

MIT @ g1eny0ung
