# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.5.2] - 2026-12-24

### Added

- Add zero-dependency HTTP `Link` header serialization via `serialize(&[Link])` and `Link::to_header_value()`, serializing from `raw_uri` and ordered `params` while preserving link order, parameter casing, duplicates, and valueless flags ([#27](https://github.com/g1eny0ung/parse_link_header/pull/27)).
- Add RFC 8187 extended parameter encoding via `ExtValue::encode()` (supporting `UTF-8` and `ISO-8859-1`) and strict validation for `*`-suffixed parameters ([#27](https://github.com/g1eny0ung/parse_link_header/pull/27)).
- Add `ErrorKind::InvalidExtValue` for invalid RFC 8187 extended parameter values ([#27](https://github.com/g1eny0ung/parse_link_header/pull/27)).

### Documentation

- Add serialization and `ExtValue::encode()` examples to `README.md` and crate-level rustdoc ([#27](https://github.com/g1eny0ung/parse_link_header/pull/27)).

## [0.5.1] - 2026-12-03

### Fixed

- Decouple the returned `&str` lifetime of `Link::param_values()` from the `name` argument lifetime so values borrowed from `Link` remain usable after a temporary query name is dropped.

### Changed

- Skip duplicate relation names within a single `Link` in `parse_with_rel()` to avoid redundant `Link::clone()` calls.

### Documentation

- Clarify `Link::param()` documentation in rustdoc and `README.md` regarding valueless first matches and point to `Link::param_values()`.

## [0.5.0] - 2026-12-02

### Added

- Support RFC 8288 valueless parameters (e.g. `crossorigin`), repeatable parameters (e.g. `hreflang`), duplicate `rel` entries (e.g. multiple `rel=preload`), and whitespace-separated multi-value `rel` (e.g. `rel="next prefetch"`).
- Add ergonomic helper methods on `Link`: `rels()`, `param()`, `param_values()`, `has_param()`, `ext_param()`, and `title()`.
- Add zero-dependency RFC 8187 extended parameter decoder (`ExtValue::parse`, supporting `UTF-8` and `ISO-8859-1`).
- Add `Error::kind()` and derive `Clone` on `Link` and `Eq` on `Link`, `Error`, and `ErrorKind`.

### Changed (Breaking)

- `parse()` now returns `Result<Vec<Link>>` instead of `Result<LinkMap>`; removed `LinkMap` type alias (`parse_with_rel()` remains for `RelLinkMap` pagination lookup and now indexes each whitespace-separated `rel`).
- `Link.params` changed from `HashMap<String, String>` to `Vec<(String, Option<String>)>` to preserve parameter ordering, duplicates, and valueless flags.
- Marked `ErrorKind` as `#[non_exhaustive]`, removed `ErrorKind::InternalError` and `ErrorKind::MalformedQuery`, and removed legacy `From<&Error>`.
- Accept RFC 3986 valueless query parameters (e.g. `?debug`, previously returning `MalformedQuery`) and empty query segments (e.g. `?page=2&`) instead of failing.

## [0.4.2] - 2026-12-02

### Changed

- Implement zero-dependency RFC 8288 `Link` header parser supporting quoted-strings with commas, semicolons, spaces, and escape sequences (fixes [#16](https://github.com/g1eny0ung/parse_link_header/issues/16)) [#21](https://github.com/g1eny0ung/parse_link_header/pull/21)
- Upgrade to Rust edition 2021, remove `regex` and `lazy_static` dependencies, and clean up Cargo/rustdoc warnings [#20](https://github.com/g1eny0ung/parse_link_header/pull/20)
- Split `src/lib.rs` into `error`, `parser`, and `tests` modules [#22](https://github.com/g1eny0ung/parse_link_header/pull/22)

## [0.4.1] - 2026-04-13

### Changed

- Avoid an unnecessary memory allocation when building queries [#19](https://github.com/g1eny0ung/parse_link_header/pull/19)

## [0.4.0] - 2024-08-17

### Changed

- Upgrade `http` to version `1` [#17](https://github.com/g1eny0ung/parse_link_header/pull/17)

## [0.3.2] - 2022-01-11

### Changed

- Refactor `parse()`, `parse_with_rel()` for speed [bb9918c](https://github.com/g1eny0ung/parse_link_header/commit/bb9918c80a8e28a8bc62a34e911e161153df94e2)

## [0.3.0] - 2022-01-08

### Added

- Implement feature to use `url::Url` rather than `http::Uri` by @mdharm in <https://github.com/g1eny0ung/parse_link_header/pull/10>
- Add `parse_with_rel()` for when the `rel` parameter MUST be present by @mdharm in <https://github.com/g1eny0ung/parse_link_header/pull/11>

### Changed

- Add proper type for Result<T, E> by @mdharm in <https://github.com/g1eny0ung/parse_link_header/pull/5>
- Move regular expression compilation to `lazy_static!` by @mdharm in <https://github.com/g1eny0ung/parse_link_header/pull/9>
