use std::collections::HashMap;

use crate::*;

#[test]
fn parse_link_header_works() {
    let link_header = r#"<https://api.github.com/repositories/41986369/contributors?page=2>; rel="next", <https://api.github.com/repositories/41986369/contributors?page=14>; rel="last""#;
    let expected = vec![
        Link {
            uri: "https://api.github.com/repositories/41986369/contributors?page=2"
                .parse()
                .unwrap(),
            raw_uri: "https://api.github.com/repositories/41986369/contributors?page=2".to_string(),
            queries: [("page".to_string(), "2".to_string())]
                .into_iter()
                .collect(),
            params: vec![("rel".to_string(), Some("next".to_string()))],
        },
        Link {
            uri: "https://api.github.com/repositories/41986369/contributors?page=14"
                .parse()
                .unwrap(),
            raw_uri: "https://api.github.com/repositories/41986369/contributors?page=14"
                .to_string(),
            queries: [("page".to_string(), "14".to_string())]
                .into_iter()
                .collect(),
            params: vec![("rel".to_string(), Some("last".to_string()))],
        },
    ];

    let parsed = parse(link_header).unwrap();
    assert_eq!(expected, parsed);

    #[cfg(not(feature = "url"))]
    {
        let rel_link_expected = vec![Link {
            uri: "/foo/bar".parse().unwrap(),
            raw_uri: "/foo/bar".to_string(),
            queries: HashMap::new(),
            params: vec![("rel".to_string(), Some("foo/bar".to_string()))],
        }];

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
            raw_uri: "https://api.github.com/repositories/41986369/contributors?page=2".to_string(),
            queries: [("page".to_string(), "2".to_string())]
                .into_iter()
                .collect(),
            params: vec![("rel".to_string(), Some("next".to_string()))],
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
                .into_iter()
                .collect(),
            params: vec![("rel".to_string(), Some("last".to_string()))],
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
                params: vec![("rel".to_string(), Some("foo/bar".to_string()))],
            },
        );

        let rel_link_parsed = parse_with_rel(r#"</foo/bar>; rel="foo/bar""#).unwrap();
        assert_eq!(rel_link_expected, rel_link_parsed);
    }
}

#[test]
fn parse_link_header_should_err() {
    let err = parse("<>").unwrap_err();
    assert_eq!(err.kind(), ErrorKind::InvalidURI);
}

#[test]
fn parse_with_rel_should_err() {
    let err = parse_with_rel(r#"<http://local.host/foo/bar>; type="foo/bar""#).unwrap_err();
    assert_eq!(err.kind(), ErrorKind::MissingRel);

    let err = parse_with_rel(r#"<http://local.host/foo/bar>; rel="   ""#).unwrap_err();
    assert_eq!(err.kind(), ErrorKind::MissingRel);

    let err = parse_with_rel(r#"<http://local.host/foo/bar>; rel"#).unwrap_err();
    assert_eq!(err.kind(), ErrorKind::MissingRel);
}

#[test]
fn sentry_paginating_results() {
    let link_header = r#"<https://sentry.io/api/0/projects/1/groups/?&cursor=1420837590:0:1>; rel="previous"; results="false", <https://sentry.io/api/0/projects/1/groups/?&cursor=1420837533:0:0>; rel="next"; results="true""#;
    let expected = vec![
        Link {
            uri: "https://sentry.io/api/0/projects/1/groups/?&cursor=1420837590:0:1"
                .parse()
                .unwrap(),
            raw_uri: "https://sentry.io/api/0/projects/1/groups/?&cursor=1420837590:0:1"
                .to_string(),
            queries: [("cursor".to_string(), "1420837590:0:1".to_string())]
                .into_iter()
                .collect(),
            params: vec![
                ("rel".to_string(), Some("previous".to_string())),
                ("results".to_string(), Some("false".to_string())),
            ],
        },
        Link {
            uri: "https://sentry.io/api/0/projects/1/groups/?&cursor=1420837533:0:0"
                .parse()
                .unwrap(),
            raw_uri: "https://sentry.io/api/0/projects/1/groups/?&cursor=1420837533:0:0"
                .to_string(),
            queries: [("cursor".to_string(), "1420837533:0:0".to_string())]
                .into_iter()
                .collect(),
            params: vec![
                ("rel".to_string(), Some("next".to_string())),
                ("results".to_string(), Some("true".to_string())),
            ],
        },
    ];

    let parsed = parse(link_header).unwrap();
    assert_eq!(expected, parsed);
}

#[test]
fn test_error_display_and_kind() {
    let invalid_uri = Error(ErrorKind::InvalidURI);
    assert_eq!(invalid_uri.kind(), ErrorKind::InvalidURI);
    assert_eq!(format!("{}", invalid_uri), "unable to parse URI component");

    let malformed = Error(ErrorKind::MalformedParam);
    assert_eq!(malformed.kind(), ErrorKind::MalformedParam);
    assert_eq!(format!("{}", malformed), "malformed parameter list");

    let missing_rel = Error(ErrorKind::MissingRel);
    assert_eq!(missing_rel.kind(), ErrorKind::MissingRel);
    assert_eq!(format!("{}", missing_rel), "missing 'rel' parameter");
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
        next.param("title"),
        Some(r#"a, b; c=d <e> "quoted" \ slash"#)
    );

    let last = parsed.get("last").unwrap();
    assert_eq!(last.raw_uri, "https://example.com/2");
    assert_eq!(last.param("title"), Some(""));
}

#[test]
fn unquoted_token_params_and_whitespace() {
    let link_header = "  <https://example.com/1> ; rel = next ; title = page2 , <https://example.com/2>; rel=last  ";
    let parsed = parse_with_rel(link_header).unwrap();

    assert_eq!(parsed.len(), 2);
    assert_eq!(parsed.get("next").unwrap().raw_uri, "https://example.com/1");
    assert_eq!(parsed.get("next").unwrap().param("title"), Some("page2"));
    assert_eq!(parsed.get("last").unwrap().raw_uri, "https://example.com/2");
}

#[test]
fn case_insensitive_param_lookup_preserves_original_key_case() {
    let link_header = r#"<https://example.com/1>; REL="next"; Title="Hello World""#;
    let parsed = parse_with_rel(link_header).unwrap();

    let next = parsed.get("next").unwrap();
    assert_eq!(
        next.params,
        vec![
            ("REL".to_string(), Some("next".to_string())),
            ("Title".to_string(), Some("Hello World".to_string())),
        ]
    );
    assert_eq!(next.param("rel"), Some("next"));
    assert_eq!(next.param("title"), Some("Hello World"));
}

#[test]
fn early_hints_duplicate_rels_and_valueless_params() {
    let link_header = r#"<https://example.com/app.css>; rel=preload; as=style, <https://example.com/app.js>; rel=preload; as=script; crossorigin"#;
    let links = parse(link_header).unwrap();

    assert_eq!(links.len(), 2);
    assert_eq!(links[0].raw_uri, "https://example.com/app.css");
    assert_eq!(links[0].rels().collect::<Vec<_>>(), vec!["preload"]);
    assert_eq!(links[0].param("as"), Some("style"));
    assert!(!links[0].has_param("crossorigin"));

    assert_eq!(links[1].raw_uri, "https://example.com/app.js");
    assert_eq!(links[1].rels().collect::<Vec<_>>(), vec!["preload"]);
    assert_eq!(links[1].param("as"), Some("script"));
    assert!(links[1].has_param("crossorigin"));
    assert!(links[1].has_param("CrossOrigin"));
    assert_eq!(links[1].param("crossorigin"), None);
}

#[test]
fn multi_value_rel_in_parse_and_parse_with_rel() {
    let link_header =
        r#"<https://example.com/1>; rel="next prefetch", <https://example.com/2>; rel="last""#;

    let links = parse(link_header).unwrap();
    assert_eq!(
        links[0].rels().collect::<Vec<_>>(),
        vec!["next", "prefetch"]
    );

    let map = parse_with_rel(link_header).unwrap();
    assert_eq!(map.len(), 3);
    assert_eq!(map.get("next"), map.get("prefetch"));
    assert_eq!(map.get("next").unwrap().raw_uri, "https://example.com/1");
    assert_eq!(map.get("last").unwrap().raw_uri, "https://example.com/2");
}

#[test]
fn duplicate_params_and_first_rel_precedence() {
    let link_header =
        r#"<https://example.com/1>; rel="first"; rel="second"; hreflang=en; HrefLang=de"#;
    let links = parse(link_header).unwrap();

    assert_eq!(links[0].rels().collect::<Vec<_>>(), vec!["first"]);
    assert_eq!(
        links[0].param_values("hreflang").collect::<Vec<_>>(),
        vec!["en", "de"]
    );
    assert_eq!(links[0].param("hreflang"), Some("en"));
}

#[test]
fn rfc8187_ext_value_decoding_and_title_fallback() {
    let link_header = concat!(
        r#"<https://example.com/1>; rel="next"; title="fallback"; title*=UTF-8'en'hello%20%E4%B8%96%E7%95%8C, "#,
        r#"<https://example.com/2>; rel="prev"; title*=iso-8859-1''caf%E9, "#,
        r#"<https://example.com/3>; rel="first"; title="plain"; title*=invalid, "#,
        r#"<https://example.com/4>; rel="last"; title*=UTF-8''%ZZ"#
    );

    let links = parse(link_header).unwrap();
    assert_eq!(links.len(), 4);

    let ext0 = links[0].ext_param("title*").unwrap();
    assert_eq!(
        ext0,
        ExtValue {
            charset: "UTF-8".to_string(),
            language: Some("en".to_string()),
            value: "hello 世界".to_string(),
        }
    );
    assert_eq!(links[0].title().as_deref(), Some("hello 世界"));

    let ext1 = links[1].ext_param("title*").unwrap();
    assert_eq!(
        ext1,
        ExtValue {
            charset: "iso-8859-1".to_string(),
            language: None,
            value: "café".to_string(),
        }
    );
    assert_eq!(links[1].title().as_deref(), Some("café"));

    // Invalid title* falls back to plain title
    assert_eq!(links[2].ext_param("title*"), None);
    assert_eq!(links[2].title().as_deref(), Some("plain"));

    // Invalid percent encoding yields None
    assert_eq!(links[3].ext_param("title*"), None);
    assert_eq!(links[3].title(), None);

    // Unencoded '*' or other non-attr-char in title* must be rejected and fall back to title
    let fallback_links =
        parse(r#"<https://example.com/5>; rel="next"; title="Fallback"; title*=UTF-8''foo*bar"#)
            .unwrap();
    assert_eq!(fallback_links[0].ext_param("title*"), None);
    assert_eq!(fallback_links[0].title().as_deref(), Some("Fallback"));

    // Direct ExtValue::parse edge cases
    assert_eq!(ExtValue::parse("''abc"), None);
    assert_eq!(ExtValue::parse("SHIFT_JIS'ja'abc"), None);
    assert_eq!(ExtValue::parse("UTF-8''%FF"), None);
    assert_eq!(ExtValue::parse("UTF-8''%2"), None);
    assert_eq!(ExtValue::parse("UTF-8''foo*bar"), None);
    assert_eq!(ExtValue::parse("UTF-8''foo bar"), None);
    assert_eq!(ExtValue::parse("UTF-8''foo'bar"), None);
    assert_eq!(
        ExtValue::parse("UTF-8''foo%2Abar").map(|e| e.value),
        Some("foo*bar".to_string())
    );
}

#[test]
fn rfc3986_query_edge_cases() {
    let link_header =
        r#"<https://example.com/items?debug&page=2&&empty=&>, <https://example.com/empty?>"#;
    let links = parse(link_header).unwrap();
    assert_eq!(links.len(), 2);

    assert_eq!(links[0].queries.get("debug").map(String::as_str), Some(""));
    assert_eq!(links[0].queries.get("page").map(String::as_str), Some("2"));
    assert_eq!(links[0].queries.get("empty").map(String::as_str), Some(""));
    assert_eq!(links[0].queries.len(), 3);

    assert!(links[1].queries.is_empty());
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

    // Trailing semicolon, empty unquoted value, junk after param name or quote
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
    assert_eq!(
        parse(r#"<https://example.com/1>; foo bar"#),
        Err(Error(ErrorKind::MalformedParam))
    );
}

#[test]
fn param_values_lifetime_decoupled_from_name() {
    let links =
        parse(r#"<https://example.com/doc>; rel=alternate; hreflang=en; hreflang=de"#).unwrap();
    let link = &links[0];

    let temp_name = String::from("hreflang");
    let first_lang: Option<&str> = link.param_values(&temp_name).next();
    drop(temp_name);
    assert_eq!(first_lang, Some("en"));

    let temp_name = String::from("HREFLANG");
    let all_langs: Vec<&str> = link.param_values(&temp_name).collect();
    drop(temp_name);
    assert_eq!(all_langs, vec!["en", "de"]);
}

#[test]
fn param_returns_none_when_first_match_is_valueless() {
    let links = parse(r#"<https://example.com/1>; rel=next; foo; foo=bar; foo=baz"#).unwrap();
    let link = &links[0];

    assert!(link.has_param("foo"));
    assert_eq!(link.param("foo"), None);
    assert_eq!(
        link.param_values("foo").collect::<Vec<_>>(),
        vec!["bar", "baz"]
    );
}

#[test]
fn parse_with_rel_deduplicates_repeated_rels_within_link() {
    let links = parse_with_rel(r#"<https://example.com/1>; rel="next next prev next""#).unwrap();
    assert_eq!(links.len(), 2);
    assert_eq!(links.get("next").unwrap().raw_uri, "https://example.com/1");
    assert_eq!(links.get("prev").unwrap().raw_uri, "https://example.com/1");
}
