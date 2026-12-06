//! Security invariant assertions shared by the fuzz targets and corpus regression tests.

use std::collections::HashSet;

use oxblade_basecoat::html::is_allowed_secondary_attr;

/// Decode a single HTML attribute entity pass so URL checks see what a browser sees.
pub fn decode_html_entities_once(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let bytes = input.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'&'
            && let Some(semi_rel) = bytes[i + 1..].iter().position(|&b| b == b';')
            && semi_rel > 0
            && semi_rel <= 16
        {
            let entity = &input[i + 1..i + 1 + semi_rel];
            if let Some(ch) = decode_entity(entity) {
                out.push(ch);
                i += semi_rel + 2;
                continue;
            }
        }
        let Some(ch) = input[i..].chars().next() else {
            break;
        };
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

fn decode_entity(entity: &str) -> Option<char> {
    if let Some(hex) = entity.strip_prefix("#x").or_else(|| entity.strip_prefix("#X")) {
        if hex.is_empty() || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        return u32::from_str_radix(hex, 16).ok().and_then(char::from_u32);
    }
    if let Some(dec) = entity.strip_prefix('#') {
        if dec.is_empty() || !dec.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        return dec.parse::<u32>().ok().and_then(char::from_u32);
    }
    match entity.to_ascii_lowercase().as_str() {
        "amp" => Some('&'),
        "lt" => Some('<'),
        "gt" => Some('>'),
        "quot" => Some('"'),
        "apos" => Some('\''),
        "colon" => Some(':'),
        "tab" => Some('\t'),
        "newline" => Some('\n'),
        _ => None,
    }
}

/// Verify an ID validated by `oxblade_basecoat::html::validate_id`.
pub fn assert_safe_id(id: &str) {
    assert!(!id.is_empty(), "validated ID must not be empty");
    assert!(id.len() <= 256, "validated ID exceeded 256 bytes: {}", id.len());
    assert!(
        !id.bytes()
            .any(|b| b.is_ascii_control() || b.is_ascii_whitespace()),
        "validated ID contains ASCII control or whitespace: {id:?}"
    );
}

/// Verify a URL value (raw or browser-decoded) contains no dangerous scheme, controls, or slashes.
pub fn assert_safe_url(url: &str, context: &str) {
    assert!(
        !url.bytes().any(|b| b.is_ascii_control()),
        "URL contains ASCII control characters: {url:?} in {context:?}"
    );
    let trimmed = url.trim();
    assert!(!trimmed.is_empty(), "URL must not be empty in {context:?}");
    assert!(
        !trimmed.starts_with("//"),
        "protocol-relative URL leaked: {url:?} in {context:?}"
    );
    assert!(
        !trimmed.contains('\\'),
        "backslash URL leaked: {url:?} in {context:?}"
    );
    let head = trimmed.split(['/', '?', '#']).next().unwrap_or("");
    if let Some((scheme, _)) = head.split_once(':') {
        let lower = scheme.to_ascii_lowercase();
        assert!(
            !matches!(lower.as_str(), "javascript" | "vbscript" | "data"),
            "executable URL scheme {scheme:?} leaked: {url:?} in {context:?}"
        );
        assert!(
            matches!(lower.as_str(), "http" | "https" | "mailto" | "tel"),
            "disallowed URL scheme {scheme:?} leaked: {url:?} in {context:?}"
        );
    }
}

/// Verify an attribute name is structurally safe, unique, and allowlisted when secondary.
fn assert_safe_attr_name(name: &str, secondary: bool, seen: &mut HashSet<String>, context: &str) {
    assert!(!name.is_empty(), "empty attribute name in {context:?}");
    assert!(
        !name
            .bytes()
            .any(|b| { b.is_ascii_control() || b.is_ascii_whitespace() || b"/=\"'<>".contains(&b) }),
        "invalid attribute name {name:?} in {context:?}"
    );
    let lower = name.to_ascii_lowercase();
    assert!(
        seen.insert(lower.clone()),
        "duplicate attribute name {name:?} in {context:?}"
    );
    if secondary {
        assert!(
            !lower.starts_with("on"),
            "secondary attribute map emitted event handler {name:?} in {context:?}"
        );
        assert!(
            lower != "srcdoc" && lower != "formaction",
            "secondary attribute map emitted dangerous attribute {name:?} in {context:?}"
        );
        assert!(
            !lower.starts_with("data-hx-") && !lower.starts_with("data-bc-"),
            "secondary attribute map emitted a behavior hook {name:?} in {context:?}"
        );
        assert!(
            is_allowed_secondary_attr(name),
            "secondary attribute map emitted non-allowlisted attribute {name:?} in {context:?}"
        );
    }
}

/// Verify a rendered attribute list from `merge_and_render_attributes` or `render_secondary_attrs`.
pub fn assert_safe_rendered_attrs(rendered: &str, secondary: bool) {
    assert!(
        !rendered.contains('<') && !rendered.contains('>'),
        "raw angle bracket leaked in rendered attributes: {rendered:?}"
    );
    if rendered.is_empty() {
        return;
    }

    let bytes = rendered.as_bytes();
    let mut i = 0;
    let mut seen = HashSet::new();

    while i < bytes.len() {
        let name_start = i;
        while i < bytes.len() && bytes[i] != b'=' {
            assert!(
                !bytes[i].is_ascii_control()
                    && !bytes[i].is_ascii_whitespace()
                    && !b"/\"'<>".contains(&bytes[i]),
                "unexpected byte {:?} outside key=\"value\" syntax at {i} in {rendered:?}",
                bytes[i] as char
            );
            i += 1;
        }
        assert!(
            i < bytes.len() && bytes[i] == b'=',
            "missing '=' after attribute name in {rendered:?}"
        );
        let name = &rendered[name_start..i];
        assert_safe_attr_name(name, secondary, &mut seen, rendered);
        i += 1;

        assert_eq!(
            bytes.get(i),
            Some(&b'"'),
            "attribute {name:?} must be double-quoted in {rendered:?}"
        );
        i += 1;
        let val_start = i;
        while i < bytes.len() && bytes[i] != b'"' {
            i += 1;
        }
        assert_eq!(
            bytes.get(i),
            Some(&b'"'),
            "unbalanced quote for attribute {name:?} in {rendered:?}"
        );
        let value = &rendered[val_start..i];
        i += 1;

        let lower = name.to_ascii_lowercase();
        if matches!(lower.as_str(), "href" | "src" | "action") {
            assert_safe_url(value, rendered);
            let decoded = decode_html_entities_once(value);
            assert_safe_url(&decoded, rendered);
        }

        if i < bytes.len() {
            assert_eq!(
                bytes[i], b' ',
                "expected single space separator between attributes at {i} in {rendered:?}"
            );
            i += 1;
            assert!(
                i < bytes.len(),
                "trailing space in rendered attributes: {rendered:?}"
            );
        }
    }
}

/// Verify rendered component HTML against XSS, handler smuggling, unsafe URLs, and bounds.
pub fn assert_safe_component_html(html: &str, max_bytes: usize) {
    assert!(
        html.len() <= max_bytes,
        "rendered HTML length {} exceeded bound {max_bytes}",
        html.len()
    );

    let lower_full = html.to_ascii_lowercase();
    assert!(
        !lower_full.contains("<script"),
        "raw <script emitted in component HTML: {:?}",
        &html[..html.len().min(300)]
    );

    let bytes = html.as_bytes();
    let mut i = 0;

    while i < bytes.len() {
        if bytes[i] != b'<' {
            assert_ne!(
                bytes[i],
                b'>',
                "raw '>' outside HTML tag at {i} in {:?}",
                &html[..html.len().min(300)]
            );
            i += 1;
            continue;
        }

        i += 1;
        assert!(i < bytes.len(), "dangling '<' at end of HTML");

        if bytes[i] == b'/' {
            // Closing tag: </name>
            i += 1;
            let name_start = i;
            while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'-') {
                i += 1;
            }
            assert!(i > name_start, "empty closing tag name at {i}");
            assert_eq!(
                bytes.get(i),
                Some(&b'>'),
                "malformed closing tag at {i} in {:?}",
                &html[name_start.saturating_sub(2)..html.len().min(i + 20)]
            );
            i += 1;
            continue;
        }

        // Opening tag: <name ...>
        let tag_start = i;
        while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'-') {
            i += 1;
        }
        assert!(i > tag_start, "empty opening tag name at {tag_start}");
        let tag_name = &html[tag_start..i];
        assert!(
            !tag_name.eq_ignore_ascii_case("script"),
            "raw <script> tag emitted"
        );

        let mut seen = HashSet::new();
        loop {
            while i < bytes.len() && bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            assert!(i < bytes.len(), "unterminated opening tag <{tag_name}>");
            if bytes[i] == b'>' {
                i += 1;
                break;
            }
            if bytes[i] == b'/' && bytes.get(i + 1) == Some(&b'>') {
                i += 2;
                break;
            }

            let attr_start = i;
            while i < bytes.len()
                && !bytes[i].is_ascii_whitespace()
                && !matches!(bytes[i], b'=' | b'>' | b'/')
            {
                i += 1;
            }
            let attr_name = &html[attr_start..i];
            assert_safe_attr_name(attr_name, false, &mut seen, html);

            let attr_lower = attr_name.to_ascii_lowercase();
            assert!(
                !attr_lower.starts_with("on"),
                "inline event handler {attr_name:?} emitted on <{tag_name}>"
            );
            assert!(
                attr_lower != "srcdoc" && attr_lower != "formaction",
                "dangerous attribute {attr_name:?} emitted on <{tag_name}>"
            );

            if bytes.get(i) == Some(&b'=') {
                i += 1;
                assert_eq!(
                    bytes.get(i),
                    Some(&b'"'),
                    "attribute {attr_name:?} on <{tag_name}> must be double-quoted"
                );
                i += 1;
                let val_start = i;
                while i < bytes.len() && bytes[i] != b'"' {
                    assert_ne!(
                        bytes[i], b'<',
                        "raw '<' inside attribute {attr_name:?} on <{tag_name}>"
                    );
                    i += 1;
                }
                assert_eq!(
                    bytes.get(i),
                    Some(&b'"'),
                    "unbalanced quote for attribute {attr_name:?} on <{tag_name}>"
                );
                let val = &html[val_start..i];
                i += 1;

                if matches!(attr_lower.as_str(), "href" | "src" | "action") {
                    assert_safe_url(val, html);
                    let decoded = decode_html_entities_once(val);
                    assert_safe_url(&decoded, html);
                }
            }
        }
    }
}
