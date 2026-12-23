use std::collections::HashMap;

use crate::{Error, ErrorKind, Link, Result, Uri};

/// Returns true if `c` is a valid HTTP token character (`tchar`) per RFC 9110 Section 5.6.2.
pub(crate) fn is_tchar(c: char) -> bool {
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

/// Parses an HTTP `Link` header value into a lossless `Vec<Link>` following RFC 8288.
pub(crate) fn parse_links(link_header: &str) -> Result<Vec<Link>> {
    let mut links = Vec::new();
    let mut parser = Parser::new(link_header);

    loop {
        parser.skip_ws();
        // RFC 9110 #rule: ignore empty list elements separated by commas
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
        if let Some(query) = uri.query() {
            for q in query.split('&') {
                if q.is_empty() {
                    continue;
                }
                match q.split_once('=') {
                    Some((key, val)) => {
                        queries.insert(key.to_string(), val.to_string());
                    }
                    None => {
                        queries.insert(q.to_string(), String::new());
                    }
                }
            }
        }

        let mut params = Vec::new();

        // parse zero or more `; key[=value]` parameters until `,` or EOF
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

                    let val = match parser.peek() {
                        Some('=') => {
                            parser.next_char();
                            parser.skip_ws();
                            let v = if parser.peek() == Some('"') {
                                parser.parse_quoted_string()?
                            } else {
                                parser.parse_unquoted_value()?
                            };
                            Some(v)
                        }
                        None | Some(';') | Some(',') => None,
                        Some(_) => return Err(Error(ErrorKind::MalformedParam)),
                    };

                    params.push((key.to_string(), val));
                }
                Some(_) => return Err(Error(ErrorKind::MalformedParam)),
            }
        }

        links.push(Link {
            uri,
            raw_uri,
            queries,
            params,
        });
    }

    Ok(links)
}
