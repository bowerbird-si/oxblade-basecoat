//! Fuzz harness for `oxblade_basecoat::html` attribute merging and validation.

use indexmap::IndexMap;
use oxblade::attributes::{AttributeBag, AttributeValue};
use oxblade_basecoat::html::{
    AttrDefault, MAX_DEPTH, MAX_ITEMS, merge_and_render_attributes, render_secondary_attrs, validate_id,
    validate_url,
};
use serde_json::{Number, Value, json};

use crate::checks::{assert_safe_id, assert_safe_rendered_attrs, assert_safe_url};

const MAX_INPUT_BYTES: usize = 64 * 1024;

/// Execute all attribute-merging, secondary-map, ID, and URL invariants on arbitrary bytes.
pub fn run(data: &[u8]) {
    let slice = &data[..data.len().min(MAX_INPUT_BYTES)];
    let text = String::from_utf8_lossy(slice);

    // 1. Direct validator checks on the raw full input (including embedded \0, \r, \n).
    check_id(&text);
    check_url(&text);

    // 2. Parse line-oriented records into bag entries, secondary map entries, and defaults.
    let mut bag_entries: IndexMap<String, AttributeValue> = IndexMap::new();
    let mut secondary_entries: IndexMap<String, Value> = IndexMap::new();
    let mut default_entries: Vec<(String, DefaultVal)> = Vec::new();
    let mut trigger_overflow = false;
    let mut trigger_deep_prepend = false;

    for (idx, line) in text.split('\n').enumerate() {
        check_id(line);
        check_url(line);

        if line == "__OVERFLOW__" {
            trigger_overflow = true;
            continue;
        }
        if line == "__DEEP_PREPEND__" {
            trigger_deep_prepend = true;
            continue;
        }

        if let Some(rest) = line.strip_prefix("B:") {
            let (k, v) = split_kv(rest);
            bag_entries.insert(k.to_owned(), parse_attr_value(v, idx));
        } else if let Some(rest) = line.strip_prefix("S:") {
            let (k, v) = split_kv(rest);
            secondary_entries.insert(k.to_owned(), parse_json_value(v, idx));
        } else if let Some(rest) = line.strip_prefix("D:") {
            let (k, v) = split_kv(rest);
            default_entries.push((k.to_owned(), parse_default_val(v, idx)));
        } else {
            let (k, v) = split_kv(line);
            bag_entries.insert(k.to_owned(), parse_attr_value(v, idx));
            secondary_entries.insert(k.to_owned(), parse_json_value(v, idx));
            if default_entries.len() < 32 {
                default_entries.push((k.to_owned(), parse_default_val(v, idx)));
            }
        }
    }

    if trigger_deep_prepend {
        let mut nested = AttributeValue::Text("deep".to_owned());
        for _ in 0..=(MAX_DEPTH + 4) {
            nested = AttributeValue::Prepended(Box::new(nested));
        }
        bag_entries.insert("data-deep".to_owned(), nested);
    }

    let standard_defaults: &[(&str, AttrDefault<'_>)] = &[
        ("class", AttrDefault::Text("btn")),
        ("style", AttrDefault::Text("color: inherit")),
        ("href", AttrDefault::Text("/safe/default")),
        ("src", AttrDefault::Text("/static/default.png")),
        ("action", AttrDefault::Text("/submit")),
        ("aria-expanded", AttrDefault::Bool(false)),
        ("aria-label", AttrDefault::Text("Default label")),
        ("data-state", AttrDefault::Text("closed")),
        ("data-omitted", AttrDefault::Omit),
    ];

    let borrowed_defaults: Vec<(&str, AttrDefault<'_>)> = default_entries
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_attr_default()))
        .collect();

    // 3. Test merge_and_render_attributes with parsed bag + standard defaults and parsed defaults.
    let bag = AttributeBag::new(bag_entries.clone());
    check_merge(&bag, standard_defaults);
    check_merge(&bag, &borrowed_defaults);
    check_merge(&bag, &[]);

    // 4. Test render_secondary_attrs with parsed secondary map + standard/parsed defaults.
    check_secondary(&secondary_entries, standard_defaults);
    check_secondary(&secondary_entries, &borrowed_defaults);
    check_secondary(&secondary_entries, &[]);

    // 5. Probe each individual entry in isolation so one rejected key cannot mask another.
    for (k, v) in &bag_entries {
        let mut single = IndexMap::new();
        single.insert(k.clone(), v.clone());
        let single_bag = AttributeBag::new(single);
        check_merge(&single_bag, standard_defaults);
        check_merge(&single_bag, &[]);
    }
    for (k, v) in &secondary_entries {
        let mut single = IndexMap::new();
        single.insert(k.clone(), v.clone());
        check_secondary(&single, standard_defaults);
        check_secondary(&single, &[]);
    }

    // 6. Probe raw full text (which may include \0, \r, \n, quotes, <, >) as values for key slots.
    for key in [
        "class",
        "style",
        "href",
        "src",
        "action",
        "aria-label",
        "data-payload",
    ] {
        let mut raw_bag = IndexMap::new();
        raw_bag.insert(key.to_owned(), AttributeValue::Text(text.clone().into_owned()));
        check_merge(&AttributeBag::new(raw_bag), standard_defaults);

        let mut raw_sec = IndexMap::new();
        raw_sec.insert(key.to_owned(), Value::String(text.clone().into_owned()));
        check_secondary(&raw_sec, standard_defaults);
    }

    // 7. Probe raw full text as an attribute name itself.
    let mut name_bag = IndexMap::new();
    name_bag.insert(text.clone().into_owned(), AttributeValue::Text("v".to_owned()));
    check_merge(&AttributeBag::new(name_bag), &[]);

    let mut name_sec = IndexMap::new();
    name_sec.insert(text.into_owned(), Value::String("v".to_owned()));
    check_secondary(&name_sec, &[]);

    // 8. Probe MAX_ITEMS overflow handling without panicking.
    if trigger_overflow {
        let mut big_sec = IndexMap::with_capacity(MAX_ITEMS + 2);
        let mut big_bag = IndexMap::with_capacity(MAX_ITEMS + 2);
        for i in 0..=(MAX_ITEMS + 1) {
            let k = format!("data-k{i}");
            big_sec.insert(k.clone(), Value::String("x".to_owned()));
            big_bag.insert(k, AttributeValue::Text("x".to_owned()));
        }
        assert!(render_secondary_attrs(&big_sec, &[]).is_err());
        assert!(merge_and_render_attributes(&AttributeBag::new(big_bag), &[]).is_err());
    }
}

enum DefaultVal {
    Text(String),
    Bool(bool),
    Omit,
}

impl DefaultVal {
    fn as_attr_default(&self) -> AttrDefault<'_> {
        match self {
            Self::Text(s) => AttrDefault::Text(s),
            Self::Bool(b) => AttrDefault::Bool(*b),
            Self::Omit => AttrDefault::Omit,
        }
    }
}

fn split_kv(line: &str) -> (&str, &str) {
    match line.split_once('=') {
        Some((k, v)) => (k, v),
        None => (line, line),
    }
}

fn parse_attr_value(raw: &str, seed: usize) -> AttributeValue {
    match raw {
        "__BOOL_TRUE__" => AttributeValue::Bool(true),
        "__BOOL_FALSE__" => AttributeValue::Bool(false),
        "__NULL__" => AttributeValue::Null,
        "__INT__" => AttributeValue::Integer(seed as i64),
        "__FLOAT__" => AttributeValue::Float(1.5),
        "__ARRAY__" => AttributeValue::Array(IndexMap::from([(
            "0".to_owned(),
            AttributeValue::Text("nested".to_owned()),
        )])),
        _ => match seed % 6 {
            0 => AttributeValue::Text(raw.to_owned()),
            1 => AttributeValue::Html(raw.to_owned()),
            2 => AttributeValue::Stringable(raw.to_owned()),
            3 => AttributeValue::Escapable {
                text: raw.to_owned(),
                escape: true,
            },
            4 => AttributeValue::Prepended(Box::new(AttributeValue::Text(raw.to_owned()))),
            _ => AttributeValue::Text(raw.to_owned()),
        },
    }
}

fn parse_json_value(raw: &str, seed: usize) -> Value {
    match raw {
        "__BOOL_TRUE__" => Value::Bool(true),
        "__BOOL_FALSE__" => Value::Bool(false),
        "__NULL__" => Value::Null,
        "__INT__" => Value::Number(Number::from(seed as u64)),
        "__ARRAY__" => json!(["bad"]),
        "__OBJECT__" => json!({"bad": true}),
        _ => Value::String(raw.to_owned()),
    }
}

fn parse_default_val(raw: &str, seed: usize) -> DefaultVal {
    match raw {
        "__BOOL_TRUE__" => DefaultVal::Bool(true),
        "__BOOL_FALSE__" => DefaultVal::Bool(false),
        "__OMIT__" => DefaultVal::Omit,
        _ if seed % 11 == 10 => DefaultVal::Omit,
        _ => DefaultVal::Text(raw.to_owned()),
    }
}

fn check_id(input: &str) {
    if let Ok(id) = validate_id(input) {
        assert_safe_id(id);
    }
}

fn check_url(input: &str) {
    if let Ok(url) = validate_url(input) {
        assert_safe_url(url, input);
    }
}

fn check_merge(bag: &AttributeBag, defaults: &[(&str, AttrDefault<'_>)]) {
    if let Ok(rendered) = merge_and_render_attributes(bag, defaults) {
        assert_safe_rendered_attrs(&rendered, false);
    }
}

fn check_secondary(map: &IndexMap<String, Value>, defaults: &[(&str, AttrDefault<'_>)]) {
    if let Ok(rendered) = render_secondary_attrs(map, defaults) {
        assert_safe_rendered_attrs(&rendered, true);
    }
}
