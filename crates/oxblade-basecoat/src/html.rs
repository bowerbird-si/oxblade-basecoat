//! Shared validation, attribute merging, and slot rendering.
//!
//! ```
//! use oxblade_basecoat::html::{validate_id, validate_url};
//! assert!(validate_id("menu-1").is_ok());
//! assert!(validate_url("/help").is_ok());
//! ```

use std::{borrow::Cow, fmt::Write};

use indexmap::IndexMap;
use oxblade::{
    attributes::{AttributeBag, AttributeValue},
    encode::{e, e_with_double_encode},
    error::Result,
    extend::{ComponentContext, Output},
};
use serde_json::Value;

use crate::{Error, error::render_error};

/// Maximum nesting depth for recursive component data.
pub const MAX_DEPTH: usize = 16;
/// Maximum number of entries in component collections.
pub const MAX_ITEMS: usize = 2_000;

/// A scalar default for an HTML attribute.
///
/// ```
/// use oxblade_basecoat::html::AttrDefault;
/// let default_class = AttrDefault::Text("btn");
/// ```
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub enum AttrDefault<'a> {
    /// Text that will be HTML-escaped.
    Text(&'a str),
    /// A presence flag, or a textual Boolean for ARIA attributes.
    Bool(bool),
    /// No default value.
    Omit,
}

impl<'a> From<Option<&'a str>> for AttrDefault<'a> {
    fn from(value: Option<&'a str>) -> Self {
        value.map_or(Self::Omit, Self::Text)
    }
}

/// Check that an ID is nonempty, at most 256 bytes, and contains no ASCII whitespace or controls.
///
/// ```
/// assert!(oxblade_basecoat::html::validate_id("bad id").is_err());
/// ```
pub fn validate_id(id: &str) -> Result<&str> {
    if id.is_empty() || id.len() > 256 || id.bytes().any(invalid_ascii) {
        return Err(Error::InvalidId.into());
    }
    Ok(id)
}

/// Trim a URL and reject controls, network-path references, and unapproved schemes.
///
/// ```
/// assert_eq!(oxblade_basecoat::html::validate_url(" /help ").ok(), Some("/help"));
/// ```
pub fn validate_url(url: &str) -> Result<&str> {
    let trimmed = url.trim();
    // Browsers interpret backslashes as slashes in HTTP(S) URLs.
    if url.bytes().any(|byte| byte.is_ascii_control())
        || trimmed.is_empty()
        || trimmed.starts_with("//")
        || trimmed.contains('\\')
    {
        return Err(Error::UnsafeUrl.into());
    }
    let head = trimmed.split(['/', '?', '#']).next().unwrap_or_default();
    if let Some((scheme, _)) = head.split_once(':')
        && !["http", "https", "mailto", "tel"]
            .iter()
            .any(|allowed| scheme.eq_ignore_ascii_case(allowed))
    {
        return Err(Error::UnsafeUrl.into());
    }
    Ok(trimmed)
}

/// Check that a name can be serialized as an HTML attribute.
///
/// ```
/// assert!(oxblade_basecoat::html::validate_attr_name("wire:click").is_ok());
/// ```
pub fn validate_attr_name(name: &str) -> Result<()> {
    if name.is_empty()
        || name
            .bytes()
            .any(|byte| invalid_ascii(byte) || b"/=\"'<>".contains(&byte))
    {
        return Err(Error::InvalidAttributeName.into());
    }
    Ok(())
}

fn invalid_ascii(byte: u8) -> bool {
    byte.is_ascii_control() || byte.is_ascii_whitespace()
}

/// Check the case-insensitive allowlist for a data-driven attribute map.
///
/// Plain `data-*` attributes are allowed, but HTMX directives (`data-hx-*`), Basecoat companion
/// hooks (`data-bc-*`), and Basecoat runtime initialization markers (`data-basecoat-component`,
/// `data-*-initialized`) must come from trusted templates or component code.
///
/// ```
/// use oxblade_basecoat::html::is_allowed_secondary_attr;
/// assert!(is_allowed_secondary_attr("aria-label"));
/// assert!(!is_allowed_secondary_attr("OnClick"));
/// assert!(!is_allowed_secondary_attr("data-tabs-initialized"));
/// ```
pub fn is_allowed_secondary_attr(name: &str) -> bool {
    if validate_attr_name(name).is_err() {
        return false;
    }
    let name = name.to_ascii_lowercase();
    if name.starts_with("data-hx-")
        || name.starts_with("data-bc-")
        || name == "data-basecoat-component"
        || (name.starts_with("data-") && name.ends_with("-initialized"))
    {
        return false;
    }
    name.starts_with("data-")
        || name.starts_with("aria-")
        || matches!(
            name.as_str(),
            "id" | "class"
                | "style"
                | "role"
                | "title"
                | "tabindex"
                | "name"
                | "value"
                | "type"
                | "placeholder"
                | "disabled"
                | "readonly"
                | "required"
                | "checked"
                | "selected"
                | "open"
                | "hidden"
                | "dir"
                | "lang"
                | "target"
                | "rel"
                | "href"
                | "src"
                | "alt"
                | "width"
                | "height"
                | "autocomplete"
                | "autocorrect"
                | "spellcheck"
                | "min"
                | "max"
                | "step"
                | "pattern"
                | "rows"
                | "cols"
                | "for"
                | "multiple"
                | "accept"
                | "autofocus"
                | "novalidate"
                | "method"
                | "enctype"
                | "maxlength"
                | "minlength"
                | "size"
                | "list"
                | "inputmode"
                | "enterkeyhint"
                | "capture"
                | "colspan"
                | "rowspan"
                | "scope"
                | "headers"
                | "abbr"
                | "download"
                | "referrerpolicy"
                | "loading"
                | "decoding"
                | "crossorigin"
                | "cite"
                | "datetime"
                | "label"
                | "span"
                | "start"
                | "reversed"
                | "wrap"
                | "popover"
                | "popovertarget"
                | "popovertargetaction"
                | "inert"
        )
}

/// Merge template attributes with component defaults and return escaped HTML without a leading space.
///
/// ```
/// use oxblade::attributes::AttributeBag;
/// use oxblade_basecoat::html::{AttrDefault, merge_attributes};
/// let html = merge_attributes(&AttributeBag::default(), &[("class", AttrDefault::Text("btn"))]);
/// assert_eq!(html.ok().as_deref(), Some("class=\"btn\""));
/// ```
pub fn merge_attributes(bag: &AttributeBag, defaults: &[(&str, AttrDefault<'_>)]) -> Result<String> {
    merge_and_render_attributes(bag, defaults)
}

/// Merge and serialize an oxblade bag, validating the resolved URL attributes before emission.
///
/// Use [`render_secondary_attrs`] for data-driven attribute names.
///
/// ```
/// use oxblade::attributes::AttributeBag;
/// use oxblade_basecoat::html::merge_and_render_attributes;
/// assert_eq!(merge_and_render_attributes(&AttributeBag::default(), &[]).ok(), Some(String::new()));
/// ```
pub fn merge_and_render_attributes(
    bag: &AttributeBag,
    defaults: &[(&str, AttrDefault<'_>)],
) -> Result<String> {
    merge(bag, defaults, false)
}

/// Merge a data-driven map with defaults. Only allowlisted names and scalar values are accepted.
///
/// ```
/// use indexmap::IndexMap;
/// use oxblade_basecoat::html::render_secondary_attrs;
/// let attrs = IndexMap::from([("disabled".into(), serde_json::Value::Bool(true))]);
/// assert_eq!(render_secondary_attrs(&attrs, &[]).ok().as_deref(), Some("disabled=\"disabled\""));
/// ```
pub fn render_secondary_attrs(
    map: &IndexMap<String, Value>,
    defaults: &[(&str, AttrDefault<'_>)],
) -> Result<String> {
    render_data_attrs(map, defaults, false)
}

// Component-owned defaults can contain behavior hooks, but the supplied map cannot.
pub(crate) fn render_component_attrs(
    map: &IndexMap<String, Value>,
    defaults: &[(&str, AttrDefault<'_>)],
) -> Result<String> {
    render_data_attrs(map, defaults, true)
}

fn render_data_attrs(
    map: &IndexMap<String, Value>,
    defaults: &[(&str, AttrDefault<'_>)],
    trusted_defaults: bool,
) -> Result<String> {
    if map.len() > MAX_ITEMS || defaults.len() > MAX_ITEMS {
        return Err(Error::LimitExceeded("too many secondary attributes").into());
    }
    let mut attrs = IndexMap::new();
    for (name, value) in map {
        check_secondary_name(name)?;
        let value = match value {
            Value::Null => AttributeValue::Null,
            Value::Bool(value) => AttributeValue::Bool(*value),
            Value::String(value) => AttributeValue::Text(value.clone()),
            Value::Number(value) => AttributeValue::Text(value.to_string()),
            Value::Array(_) | Value::Object(_) => return Err(Error::InvalidAttributeValue.into()),
        };
        attrs.insert(name.clone(), value);
    }
    if !trusted_defaults {
        for (name, _) in defaults {
            check_secondary_name(name)?;
        }
    }
    merge(&AttributeBag::new(attrs), defaults, true)
}

fn check_secondary_name(name: &str) -> Result<()> {
    validate_attr_name(name)?;
    if !is_allowed_secondary_attr(name) {
        return Err(Error::DisallowedAttribute(name.into()).into());
    }
    Ok(())
}

fn merge(bag: &AttributeBag, defaults: &[(&str, AttrDefault<'_>)], secondary: bool) -> Result<String> {
    if bag.all().len() > MAX_ITEMS || defaults.len() > MAX_ITEMS {
        return Err(Error::LimitExceeded("too many HTML attributes").into());
    }
    let mut spellings = IndexMap::new();
    let mut key_for = |name: &str| -> Result<String> {
        validate_attr_name(name)?;
        let mut key = name.to_ascii_lowercase();
        // AttributeBag renumbers integer keys. Shield them so valid HTML names survive the merge.
        if key.parse::<i64>().is_ok() {
            key.push('N'); // An uppercase suffix cannot collide with normalized keys.
        }
        spellings.insert(key.clone(), name.to_owned());
        Ok(key)
    };

    let mut base = IndexMap::new();
    for &(name, value) in defaults {
        let key = key_for(name)?;
        let value = match value {
            AttrDefault::Omit => continue,
            AttrDefault::Text(text) if !secondary && !is_url(&key) => AttributeValue::Text(e(text)),
            AttrDefault::Text(text) => AttributeValue::from(text),
            AttrDefault::Bool(value) => AttributeValue::Bool(value),
        };
        base.insert(key, aria_bool(name, value));
    }

    let mut supplied = IndexMap::new();
    for (name, value) in bag {
        let key = key_for(name)?;
        let value = scalar(value)?;
        supplied.insert(key, aria_bool(name, value));
    }
    // The bag treats CSS attributes as strings during merging. Don't let an absent
    // caller style become an empty declaration or a Boolean flag become PHP's "1".
    supplied.retain(|key, value| {
        if matches!(key.as_str(), "class" | "style") {
            match value {
                AttributeValue::Null | AttributeValue::Bool(false) => return false,
                AttributeValue::Bool(true) => *value = AttributeValue::from(key.as_str()),
                _ => {}
            }
        }
        true
    });
    let supplied = AttributeBag::new(supplied);
    let attrs = supplied.merge(&base, false).map_err(render_error)?;
    let mut html = String::new();
    for (key, value) in &attrs {
        if matches!(value, AttributeValue::Null | AttributeValue::Bool(false)) {
            continue;
        }
        let name = spellings.get(key).map_or(key.as_str(), String::as_str);
        let text = attribute_text(name, value)?;
        let escaped = if is_url(key) {
            let text = if !secondary && supplied.all().contains_key(key) {
                decode_blade_escapes(&text)
            } else {
                text
            };
            e(validate_url(&text)?)
        } else if secondary {
            e(&text)
        } else {
            e_with_double_encode(&text, false)
        };
        if !html.is_empty() {
            html.push(' ');
        }
        write!(html, "{name}=\"{escaped}\"").map_err(render_error)?;
    }
    Ok(html)
}

fn is_url(key: &str) -> bool {
    matches!(key, "href" | "src" | "action")
}

fn aria_bool(name: &str, value: AttributeValue) -> AttributeValue {
    if name
        .get(..5)
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case("aria-"))
        && let AttributeValue::Bool(flag) = value
    {
        return AttributeValue::Text(flag.to_string());
    }
    value
}

fn scalar(mut value: &AttributeValue) -> Result<AttributeValue> {
    for _ in 0..=MAX_DEPTH {
        match value {
            AttributeValue::Prepended(inner) => value = inner,
            AttributeValue::Array(_) => return Err(Error::InvalidAttributeValue.into()),
            _ => return Ok(value.clone()),
        }
    }
    Err(Error::LimitExceeded("attribute value nested too deeply").into())
}

fn attribute_text<'a>(name: &'a str, value: &'a AttributeValue) -> Result<Cow<'a, str>> {
    Ok(match value {
        AttributeValue::Text(text)
        | AttributeValue::Html(text)
        | AttributeValue::Stringable(text)
        | AttributeValue::Escapable { text, .. } => Cow::Borrowed(text),
        AttributeValue::Integer(value) => Cow::Owned(value.to_string()),
        AttributeValue::Float(value) => Cow::Owned(value.to_string()),
        AttributeValue::Bool(true) => Cow::Borrowed(name),
        _ => return Err(Error::InvalidAttributeValue.into()),
    })
}

// Bound oxblade strings already carry these five escapes. Decode exactly one layer
// before validating, then fully escape so the browser cannot interpret other entities as URL syntax.
fn decode_blade_escapes(text: &str) -> Cow<'_, str> {
    if !text.contains('&') {
        return Cow::Borrowed(text);
    }
    Cow::Owned(
        text.replace("&quot;", "\"")
            .replace("&#039;", "'")
            .replace("&lt;", "<")
            .replace("&gt;", ">")
            .replace("&amp;", "&"),
    )
}

/// Write a nonempty rendered slot, escaping it in plain-text mode.
///
/// For example, component renderers use `write_slot(out, cx, "slot")?` for the default slot.
pub fn write_slot(out: &mut Output, cx: &ComponentContext<'_, '_>, name: &str) -> Result<bool> {
    let text = cx.slots().text(name);
    if text.is_empty() {
        return Ok(false);
    }
    if cx.plain_text() {
        out.escaped(&text)?;
    } else {
        out.raw(&text)?;
    }
    Ok(true)
}

/// Write a nonempty slot or an escaped text prop if the slot is missing or empty.
///
/// For example, `write_slot_or_prop(out, cx, "title", Some("Notice"))?` uses the title slot first.
pub fn write_slot_or_prop(
    out: &mut Output,
    cx: &ComponentContext<'_, '_>,
    slot_name: &str,
    prop: Option<&str>,
) -> Result<bool> {
    if write_slot(out, cx, slot_name)? {
        return Ok(true);
    }
    if let Some(text) = prop.filter(|text| !text.is_empty()) {
        out.escaped(text)?;
        return Ok(true);
    }
    Ok(false)
}
