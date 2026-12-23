use crate::{
    ext_value::is_attr_char, parser::is_tchar, Error, ErrorKind, ExtValue, Link, Result, Uri,
};

pub(crate) fn serialize_link(link: &Link) -> Result<String> {
    serialize_links(std::slice::from_ref(link))
}

pub(crate) fn serialize_links(links: &[Link]) -> Result<String> {
    let mut out = String::new();
    for link in links {
        let uri = &link.raw_uri;
        if uri.is_empty()
            || uri
                .bytes()
                .any(|b| !b.is_ascii_graphic() || matches!(b, b'<' | b'>'))
            || uri.parse::<Uri>().is_err()
        {
            return Err(Error(ErrorKind::InvalidURI));
        }

        if !out.is_empty() {
            out.push_str(", ");
        }
        out.push('<');
        out.push_str(uri);
        out.push('>');
        for (key, value) in &link.params {
            write_param(&mut out, key, value.as_deref())?;
        }
    }
    Ok(out)
}

fn is_token(s: &str) -> bool {
    !s.is_empty() && s.chars().all(is_tchar)
}

fn write_param(out: &mut String, key: &str, value: Option<&str>) -> Result<()> {
    if !is_token(key) {
        return Err(Error(ErrorKind::MalformedParam));
    }
    out.push_str("; ");
    out.push_str(key);

    if let Some(name) = key.strip_suffix('*') {
        let val = value.ok_or(Error(ErrorKind::InvalidExtValue))?;
        if name.is_empty()
            || !name.bytes().all(is_attr_char)
            || !is_token(val)
            || ExtValue::parse(val).is_none()
        {
            return Err(Error(ErrorKind::InvalidExtValue));
        }
        out.push('=');
        out.push_str(val);
    } else if let Some(val) = value {
        if !val.bytes().all(|b| matches!(b, b'\t' | 0x20..=0x7E)) {
            return Err(Error(ErrorKind::MalformedParam));
        }
        out.push('=');
        if is_token(val) {
            out.push_str(val);
        } else {
            out.push('"');
            for c in val.chars() {
                if matches!(c, '\\' | '"') {
                    out.push('\\');
                }
                out.push(c);
            }
            out.push('"');
        }
    }
    Ok(())
}
