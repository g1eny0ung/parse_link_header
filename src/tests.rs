use std::collections::HashMap;

use crate::*;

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
            raw_uri: "https://api.github.com/repositories/41986369/contributors?page=2".to_string(),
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
            raw_uri: "https://api.github.com/repositories/41986369/contributors?page=2".to_string(),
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
