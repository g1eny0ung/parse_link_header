# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.4.3] - 2026-12-03

### Fixed

- Keep the first occurrence (case-insensitive match, preserving original key casing) for repeated RFC 8288 single-valued parameters (`rel`, `title`, `title*`, `media`, `type`) so `rel` map keys and `Link.params` stay consistent.
- Accept valid URI query strings with valueless flags (`?debug`), empty queries (`?`), trailing `&` (`?page=2&`), and repeated `&` (`?a=1&&b=2`) instead of returning `ErrorKind::MalformedQuery`.

### Documentation

- Pin `0.4.x` `README.md` docs.rs links (`LinkMap`, `RelLinkMap`, `Link`) to `0.4` and clarify that default URI parsing follows `http::Uri`.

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
