//! Fuzz harness for rendering `oxblade-basecoat` components through `oxblade::engine::Environment`.

use std::sync::OnceLock;

use oxblade::{
    engine::Environment,
    loader::MemoryLoader,
    value::{Value, ValueMap},
};
use serde_json::{Map, Value as Json, json};

use crate::checks::assert_safe_component_html;

const MAX_INPUT_BYTES: usize = 64 * 1024;
const MAX_OUTPUT_BYTES: usize = 4 * 1024 * 1024;

/// All components fuzzed by this target.
pub const COMPONENTS: &[&str] = &[
    "button",
    "alert",
    "badge",
    "field",
    "select",
    "combobox",
    "dialog",
    "dropdown-menu",
    "tabs",
    "sidebar",
    "command",
    "command-dialog",
    "toast",
    "toaster",
    "table",
    "breadcrumb",
    "pagination",
    "avatar",
];

static HTML_ENV: OnceLock<Environment<MemoryLoader>> = OnceLock::new();
static PLAIN_ENV: OnceLock<Environment<MemoryLoader>> = OnceLock::new();

fn build_env(plain_text: bool) -> Environment<MemoryLoader> {
    let loader = MemoryLoader::new()
        .view(
            "button",
            r#"<x-basecoat::button :id="id" :href="href" :title="title" :data-desc="description" :src="src">{{ slot_text }}</x-basecoat::button>"#,
        )
        .view(
            "alert",
            r#"<x-basecoat::alert :id="id" :title="title" :description="description">{{ slot_text }}</x-basecoat::alert>"#,
        )
        .view(
            "badge",
            r#"<x-basecoat::badge :id="id" :href="href" :title="title">{{ slot_text }}</x-basecoat::badge>"#,
        )
        .view(
            "field",
            r#"<x-basecoat::field :id="id" :label="title" :description="description" :error="error">{{ slot_text }}</x-basecoat::field>"#,
        )
        .view(
            "select",
            r#"<x-basecoat::select :id="id" :placeholder="title" :items="items" :main-attrs="main_attrs" :trigger-attrs="trigger_attrs">{{ slot_text }}</x-basecoat::select>"#,
        )
        .view(
            "combobox",
            r#"<x-basecoat::combobox :id="id" :placeholder="title" :selected="selected" :main-attrs="main_attrs" :input-attrs="trigger_attrs">{{ slot_text }}</x-basecoat::combobox>"#,
        )
        .view(
            "dialog",
            r#"<x-basecoat::dialog :id="id" :trigger="title" :title="title" :description="description" :dialog-attrs="main_attrs" :trigger-attrs="trigger_attrs">{{ slot_text }}</x-basecoat::dialog>"#,
        )
        .view(
            "dropdown-menu",
            r#"<x-basecoat::dropdown-menu :id="id" :trigger="title" :items="items" :main-attrs="main_attrs" :trigger-attrs="trigger_attrs">{{ slot_text }}</x-basecoat::dropdown-menu>"#,
        )
        .view(
            "tabs",
            r#"<x-basecoat::tabs :id="id" :tabsets="tabsets" :main-attrs="main_attrs" :tablist-attrs="trigger_attrs">{{ slot_text }}</x-basecoat::tabs>"#,
        )
        .view(
            "sidebar",
            r#"<x-basecoat::sidebar :id="id" :label="title" :header="title" :footer="description" :menu="items" :main-attrs="main_attrs" :header-attrs="trigger_attrs">{{ slot_text }}</x-basecoat::sidebar>"#,
        )
        .view(
            "command",
            r#"<x-basecoat::command :id="id" :placeholder="title" :empty-text="description" :items="items" :main-attrs="main_attrs" :input-attrs="trigger_attrs">{{ slot_text }}</x-basecoat::command>"#,
        )
        .view(
            "command-dialog",
            r#"<x-basecoat::command-dialog :id="id" :placeholder="title" :empty-text="description" :items="items" :dialog-attrs="main_attrs" :input-attrs="trigger_attrs">{{ slot_text }}</x-basecoat::command-dialog>"#,
        )
        .view(
            "toast",
            r#"<x-basecoat::toast :title="title" :description="description" :action="action" :cancel="cancel" :attrs="main_attrs">{{ slot_text }}</x-basecoat::toast>"#,
        )
        .view(
            "toaster",
            r#"<x-basecoat::toaster :id="id" :toasts="toasts" :attrs="main_attrs">{{ slot_text }}</x-basecoat::toaster>"#,
        )
        .view(
            "table",
            r#"<x-basecoat::table :id="id" :caption="title" :data-src="src">{{ slot_text }}</x-basecoat::table>"#,
        )
        .view(
            "breadcrumb",
            r#"<x-basecoat::breadcrumb :id="id" :items="items">{{ slot_text }}</x-basecoat::breadcrumb>"#,
        )
        .view(
            "pagination",
            r#"<x-basecoat::pagination :id="id" :current="current" :total="total" :base-url="href" :previous-url="src" :next-url="href" :previous-label="title" :next-label="description">{{ slot_text }}</x-basecoat::pagination>"#,
        )
        .view(
            "avatar",
            r#"<x-basecoat::avatar :id="id" :src="src" :alt="title" :fallback="description">{{ slot_text }}</x-basecoat::avatar>"#,
        );

    let builder = Environment::builder(loader).plain_text(plain_text);
    match oxblade_basecoat::register(builder) {
        Ok(registered) => registered.build(),
        Err(err) => panic!("static fuzz environment registration failed: {err}"),
    }
}

fn html_env() -> &'static Environment<MemoryLoader> {
    HTML_ENV.get_or_init(|| build_env(false))
}

fn plain_env() -> &'static Environment<MemoryLoader> {
    PLAIN_ENV.get_or_init(|| build_env(true))
}

struct FuzzCase {
    component: &'static str,
    run_all: bool,
    id: String,
    title: String,
    description: String,
    error: String,
    href: Option<String>,
    src: Option<String>,
    slot_text: String,
    items: Json,
    tabsets: Json,
    toasts: Json,
    main_attrs: Json,
    trigger_attrs: Json,
    selected: Json,
    action: Json,
    cancel: Json,
    current: usize,
    total: usize,
}

/// Parse arbitrary bytes into a component render case and verify HTML + plain-text invariants.
pub fn run(data: &[u8]) {
    if data.is_empty() {
        return;
    }
    let slice = &data[..data.len().min(MAX_INPUT_BYTES)];
    let case = parse_case(slice);
    let max_bytes = slice
        .len()
        .saturating_mul(128)
        .saturating_add(256 * 1024)
        .min(MAX_OUTPUT_BYTES);

    let targets: &[&str] = if case.run_all {
        COMPONENTS
    } else {
        std::slice::from_ref(&case.component)
    };

    for &component in targets {
        // Pass 1: full untrusted payload including fuzzed id, href, src, main_attrs, trigger_attrs.
        render_both_modes(component, &case, &case.id, true, false, max_bytes);

        // Pass 2: safe ID + empty secondary attrs so structured items/tabsets/toasts & scalar props
        // always get exercised even when fuzzed ID or attribute keys fail early validation.
        render_both_modes(component, &case, "bc-fuzz-safe", false, false, max_bytes);

        // Pass 3: Value::html scalar props in HTML mode & plain-text mode.
        render_both_modes(component, &case, "bc-fuzz-html", true, true, max_bytes);
    }
}

fn render_both_modes(
    component: &str,
    case: &FuzzCase,
    id: &str,
    include_attrs: bool,
    use_html_scalars: bool,
    max_bytes: usize,
) {
    let empty_obj = Json::Object(Map::new());
    let main_attrs = if include_attrs {
        &case.main_attrs
    } else {
        &empty_obj
    };
    let trigger_attrs = if include_attrs {
        &case.trigger_attrs
    } else {
        &empty_obj
    };
    let current_json = Json::from(case.current);
    let total_json = Json::from(case.total);

    for env in [html_env(), plain_env()] {
        let mut data = ValueMap::new();
        data.insert("id".into(), scalar_val(id, use_html_scalars));
        data.insert("title".into(), scalar_val(&case.title, use_html_scalars));
        data.insert(
            "description".into(),
            scalar_val(&case.description, use_html_scalars),
        );
        data.insert("error".into(), scalar_val(&case.error, use_html_scalars));
        data.insert(
            "href".into(),
            match &case.href {
                Some(h) => scalar_val(h, use_html_scalars),
                None => Value::Null,
            },
        );
        data.insert(
            "src".into(),
            match &case.src {
                Some(s) => scalar_val(s, use_html_scalars),
                None => Value::Null,
            },
        );
        // Never mark slot_text as Value::Html in HTML mode (Value::Html represents trusted markup
        // from template authors); keep slot_text as untrusted Value::Str so escaping is verified.
        data.insert("slot_text".into(), Value::string(case.slot_text.as_str()));
        data.insert("items".into(), Value::Json(&case.items));
        data.insert("tabsets".into(), Value::Json(&case.tabsets));
        data.insert("toasts".into(), Value::Json(&case.toasts));
        data.insert("main_attrs".into(), Value::Json(main_attrs));
        data.insert("trigger_attrs".into(), Value::Json(trigger_attrs));
        data.insert("selected".into(), Value::Json(&case.selected));
        data.insert("action".into(), Value::Json(&case.action));
        data.insert("cancel".into(), Value::Json(&case.cancel));
        data.insert("current".into(), Value::Json(&current_json));
        data.insert("total".into(), Value::Json(&total_json));

        if let Ok(rendered) = env.render(component, data) {
            assert_safe_component_html(&rendered, max_bytes);
        }
    }
}

fn scalar_val(text: &str, as_html: bool) -> Value<'_> {
    if as_html {
        Value::html(text)
    } else {
        Value::string(text)
    }
}

fn parse_case(slice: &[u8]) -> FuzzCase {
    if let Ok(text) = std::str::from_utf8(slice) {
        let trimmed = text.trim_start();
        if trimmed.starts_with('{')
            && let Ok(Json::Object(obj)) = serde_json::from_str::<Json>(trimmed)
        {
            return case_from_json(obj);
        }
    }

    let selector = slice[0];
    let component = COMPONENTS[(selector as usize) % COMPONENTS.len()];
    let run_all = (selector & 0x80) != 0 && slice.len() <= 512;
    let body = String::from_utf8_lossy(&slice[1..]);
    let mut parts = body.splitn(8, '\n');

    let id = parts.next().unwrap_or("bc-1").to_owned();
    let title = parts.next().unwrap_or("").to_owned();
    let description = parts.next().unwrap_or("").to_owned();
    let href_raw = parts.next().unwrap_or("");
    let src_raw = parts.next().unwrap_or("");
    let attr_key = parts.next().unwrap_or("data-fuzz");
    let attr_val = parts.next().unwrap_or("");
    let slot_text = parts.next().unwrap_or(&title).to_owned();

    let href = (!href_raw.is_empty()).then(|| href_raw.to_owned());
    let src = (!src_raw.is_empty()).then(|| src_raw.to_owned());

    let mut main_map = Map::new();
    main_map.insert(attr_key.to_owned(), Json::String(attr_val.to_owned()));
    main_map.insert("data-title".to_owned(), Json::String(title.clone()));
    if !href_raw.is_empty() && (selector & 0x20) != 0 {
        main_map.insert("href".to_owned(), Json::String(href_raw.to_owned()));
    }

    let mut trigger_map = Map::new();
    trigger_map.insert(attr_key.to_owned(), Json::String(attr_val.to_owned()));
    trigger_map.insert("aria-label".to_owned(), Json::String(description.clone()));

    let items = build_items_for(component, &title, &description, href_raw, attr_key, attr_val);

    let tabsets = json!([
        {
            "id": id,
            "tab": title,
            "panel": description,
            "tab_attrs": { attr_key: attr_val },
            "panel_attrs": { "data-desc": description }
        }
    ]);

    let toasts = json!([
        {
            "category": "info",
            "title": title,
            "description": description,
            "action": {
                "label": title,
                "href": href_raw,
                "onclick": "alert(1)"
            },
            "cancel": {
                "label": description,
                "onclick": "alert(2)"
            },
            "attrs": { attr_key: attr_val }
        }
    ]);

    let action = json!({
        "label": title,
        "href": if href_raw.is_empty() { Json::Null } else { Json::String(href_raw.to_owned()) },
        "onclick": "alert(1)"
    });
    let cancel = json!({
        "label": description,
        "onclick": "alert(2)"
    });
    let selected = json!([{ "value": title, "label": description }]);

    FuzzCase {
        component,
        run_all,
        id,
        title,
        description: description.clone(),
        error: description,
        href,
        src,
        slot_text,
        items,
        tabsets,
        toasts,
        main_attrs: Json::Object(main_map),
        trigger_attrs: Json::Object(trigger_map),
        selected,
        action,
        cancel,
        current: 1,
        total: ((selector as usize) % 5).saturating_add(1),
    }
}

fn build_items_for(
    component: &str,
    title: &str,
    description: &str,
    href: &str,
    attr_key: &str,
    attr_val: &str,
) -> Json {
    match component {
        "breadcrumb" => json!([
            { "label": title, "href": if href.is_empty() { Json::Null } else { Json::String(href.to_owned()) } },
            { "label": description, "current": true }
        ]),
        "select" => json!([
            {
                "type": "group",
                "label": title,
                "attrs": { attr_key: attr_val },
                "items": [
                    { "value": title, "label": description, "attrs": { attr_key: attr_val } },
                    { "type": "separator" }
                ]
            }
        ]),
        "sidebar" => json!([
            {
                "type": "group",
                "label": title,
                "items": [
                    {
                        "type": "submenu",
                        "label": description,
                        "items": [
                            { "label": title, "url": if href.is_empty() { Json::Null } else { Json::String(href.to_owned()) } }
                        ]
                    }
                ]
            }
        ]),
        _ => json!([
            {
                "type": "group",
                "label": title,
                "items": [
                    {
                        "label": description,
                        "href": if href.is_empty() { Json::Null } else { Json::String(href.to_owned()) },
                        "attrs": { attr_key: attr_val }
                    },
                    { "type": "separator" }
                ]
            }
        ]),
    }
}

fn case_from_json(obj: Map<String, Json>) -> FuzzCase {
    let comp_name = obj.get("component").and_then(Json::as_str).unwrap_or("button");
    let run_all = comp_name == "*";
    let component = COMPONENTS
        .iter()
        .copied()
        .find(|&c| c == comp_name)
        .unwrap_or("button");

    let str_field = |key: &str, fallback: &str| -> String {
        obj.get(key).and_then(Json::as_str).unwrap_or(fallback).to_owned()
    };

    let id = str_field("id", "bc-seed");
    let title = str_field("title", "Title");
    let description = str_field("description", "Description");
    let error = str_field("error", "");
    let href = obj.get("href").and_then(Json::as_str).map(str::to_owned);
    let src = obj.get("src").and_then(Json::as_str).map(str::to_owned);
    let slot_text = str_field("slot", &title);

    // Optional stress generators for recursion depth and item count limits.
    let mut items = obj.get("items").cloned().unwrap_or_else(|| json!([]));
    if let Some(depth) = obj.get("depth").and_then(Json::as_u64) {
        items = build_deep_tree(component, depth.min(64) as usize);
    } else if let Some(count) = obj.get("count").and_then(Json::as_u64) {
        items = build_large_list(component, count.min(2_500) as usize);
    }

    let tabsets = obj.get("tabsets").cloned().unwrap_or_else(|| json!([]));
    let toasts = obj.get("toasts").cloned().unwrap_or_else(|| json!([]));
    let main_attrs = obj
        .get("main_attrs")
        .cloned()
        .unwrap_or_else(|| Json::Object(Map::new()));
    let trigger_attrs = obj
        .get("trigger_attrs")
        .cloned()
        .unwrap_or_else(|| Json::Object(Map::new()));
    let selected = obj.get("selected").cloned().unwrap_or(Json::Null);
    let action = obj.get("action").cloned().unwrap_or(Json::Null);
    let cancel = obj.get("cancel").cloned().unwrap_or(Json::Null);
    let current = obj.get("current").and_then(Json::as_u64).unwrap_or(1) as usize;
    let total = obj.get("total").and_then(Json::as_u64).unwrap_or(3) as usize;

    FuzzCase {
        component,
        run_all,
        id,
        title,
        description,
        error,
        href,
        src,
        slot_text,
        items,
        tabsets,
        toasts,
        main_attrs,
        trigger_attrs,
        selected,
        action,
        cancel,
        current,
        total,
    }
}

fn build_deep_tree(component: &str, depth: usize) -> Json {
    let mut current = json!([{ "label": "leaf", "value": "leaf" }]);
    let node_type = if component == "sidebar" {
        "submenu"
    } else {
        "group"
    };
    for level in 0..depth {
        current = json!([{
            "type": node_type,
            "label": format!("level-{level}"),
            "items": current
        }]);
    }
    current
}

fn build_large_list(component: &str, count: usize) -> Json {
    let mut entries = Vec::with_capacity(count);
    for i in 0..count {
        if component == "breadcrumb" {
            entries.push(json!({ "label": format!("crumb-{i}"), "href": format!("/p/{i}") }));
        } else {
            entries.push(json!({ "label": format!("item-{i}"), "value": format!("v-{i}") }));
        }
    }
    Json::Array(entries)
}
