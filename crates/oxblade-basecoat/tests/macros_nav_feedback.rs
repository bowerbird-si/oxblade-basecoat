//! Navigation and feedback markup, composition, and structured input safety.

#[path = "support/html.rs"]
mod html;

use oxblade::{
    engine::Environment,
    error::{Error, ErrorKind, Result},
    loader::MemoryLoader,
    value::{Value, ValueMap},
};
use oxblade_basecoat::{
    html::{MAX_DEPTH, MAX_ITEMS},
    icons, register,
};
use serde::Deserialize;
use serde_json::{Value as Json, json};

fn blade() -> Result<Environment<MemoryLoader>> {
    Ok(register(Environment::builder(MemoryLoader::new()))?.build())
}

fn contains(html: &str, fragments: &[&str]) {
    for fragment in fragments {
        assert!(html.contains(fragment), "missing {fragment:?} in {html}");
    }
}

#[derive(Deserialize)]
struct Oracle {
    #[serde(rename = "macro")]
    component: String,
    cases: Vec<Case>,
}

#[derive(Deserialize)]
struct Case {
    id: String,
    input: serde_json::Map<String, Json>,
    html: String,
}

fn render_case(env: &Environment<MemoryLoader>, component: &str, case: &Case) -> Result<String> {
    let mut template = format!("<x-basecoat::{component}");
    let mut data = ValueMap::new();
    for (name, value) in &case.input {
        if component == "sidebar" && matches!(name.as_str(), "header" | "footer") {
            continue;
        }
        template.push_str(&format!(r#" :{}="{name}""#, name.replace('_', "-")));
        data.insert(name.clone(), Value::Json(value));
    }
    template.push('>');
    if component == "sidebar" {
        for slot in ["header", "footer"] {
            if let Some(markup) = case.input.get(slot).and_then(Json::as_str) {
                template.push_str(&format!("<x-slot:{slot}>{markup}</x-slot:{slot}>"));
            }
        }
    }
    template.push_str(&format!("</x-basecoat::{component}>"));
    env.render_str(&template, data)
}

// These fixtures use quoted attributes and contain no literal angle brackets in attribute values.
// Normalize formatting, attribute order, presence flags and SVG artwork, not the DOM structure.
fn fixture_tokens(mut html: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    while let Some((before, rest)) = html.split_once('<') {
        if !before.trim().is_empty() {
            tokens.push(before.trim().to_owned());
        }
        if rest.starts_with("svg ")
            && let Some((_, rest)) = rest.split_once("</svg>")
        {
            tokens.push("<svg>".to_owned());
            html = rest;
            continue;
        }
        let Some((tag, rest)) = rest.split_once('>') else {
            break;
        };
        html = rest;
        let tag = tag.trim_end_matches('/').trim();
        let mut words = tag.splitn(2, char::is_whitespace);
        let name = words.next().unwrap_or_default();
        let mut tail = words.next().unwrap_or_default().trim();
        let mut attrs = Vec::new();
        while !tail.is_empty() {
            let end = tail
                .find(|c: char| c == '=' || c.is_whitespace())
                .unwrap_or(tail.len());
            let (key, remainder) = tail.split_at(end);
            let value;
            if let Some((attr, remainder)) = remainder
                .strip_prefix("=\"")
                .and_then(|quoted| quoted.split_once('"'))
            {
                value = attr;
                tail = remainder.trim_start();
            } else {
                value = "";
                tail = remainder.trim_start();
            }
            if key == "class" && value.trim().is_empty() {
                continue;
            }
            let value = match key {
                "open" | "hidden" | "disabled" | "inert" | "data-popover" | "data-toast-action"
                | "data-toast-cancel" => "",
                _ => value.trim(),
            };
            attrs.push(format!("{key}={value}"));
        }
        attrs.sort();
        tokens.push(format!("<{name} {}>", attrs.join(" ")));
    }
    tokens
}

#[test]
fn matches_basecoat_oracles_with_documented_markup_differences() -> Result<()> {
    let env = blade()?;
    for fixture in [
        include_str!("../../../fixtures/nunjucks/dropdown_menu.json"),
        include_str!("../../../fixtures/nunjucks/tabs.json"),
        include_str!("../../../fixtures/nunjucks/sidebar.json"),
        include_str!("../../../fixtures/nunjucks/command.json"),
        include_str!("../../../fixtures/nunjucks/command_dialog.json"),
        include_str!("../../../fixtures/nunjucks/toaster.json"),
        include_str!("../../../fixtures/nunjucks/toast.json"),
    ] {
        let oracle: Oracle = serde_json::from_str(fixture)
            .map_err(|error| Error::new(ErrorKind::Render, error.to_string(), None))?;
        let component = oracle.component.replace('_', "-");
        for case in oracle.cases {
            let html = render_case(&env, &component, &case)?;
            let expected = match component.as_str() {
                "tabs" if case.id == "empty-panel-edge" =>
                    case.html.replace(r#" aria-controls="empty-panel-tabs-panel-2""#, ""),
                "command-dialog" => case.html.replace(
                    r#"onpointerdown="this.dataset.backdropPress = event.target === this" onclick="if (event.target === this && this.dataset.backdropPress === 'true') this.close()""#,
                    r#"data-bc-backdrop-close="true""#,
                ),
                _ => case.html.clone(),
            };
            assert_eq!(
                fixture_tokens(&html),
                fixture_tokens(&expected),
                "{}: {}",
                component,
                case.id
            );
        }
    }
    Ok(())
}

#[test]
fn composable_navigation_and_feedback_slots() -> Result<()> {
    let env = blade()?;
    let html = env.render_str(concat!(
        r#"<x-bc-dropdown-menu id="actions" trigger="ignored" :items="[]">"#,
        r#"<x-slot:trigger><b>Actions</b></x-slot:trigger>"#,
        r#"<x-bc-dropdown-menu.item href="/help?a=1&b=2" :disabled="true"><em>Help</em></x-bc-dropdown-menu.item>"#,
        r#"<x-bc-dropdown-menu.item>More</x-bc-dropdown-menu.item></x-bc-dropdown-menu>"#,
        r#"<x-bc-tabs id="settings" :tablist-attrs="tablist"><x-slot:tablist>"#,
        r#"<x-bc-tabs.tab id="general" controls="general-panel" :selected="true">General</x-bc-tabs.tab>"#,
        r#"<x-bc-tabs.tab id="advanced" :disabled="true">Advanced</x-bc-tabs.tab></x-slot:tablist>"#,
        r#"<x-bc-tabs.panel id="general-panel" labelled-by="general"><em>Panel</em></x-bc-tabs.panel></x-bc-tabs>"#,
        r#"<x-bc-tabs id="direct"><nav role="tablist"><x-bc-tabs.tab id="nested">Direct</x-bc-tabs.tab></nav></x-bc-tabs>"#,
        r#"<x-bc-sidebar id="nav" side="right" :open="false" :breakpoint="920" :initial-mobile-open="true" header="ignored">"#,
        r#"<x-slot:header><b>Header</b></x-slot:header><x-slot:footer><i>Footer</i></x-slot:footer>"#,
        r#"<x-bc-sidebar.group id="pages" label="Pages"><x-bc-sidebar.item href="/" :current="true">"#,
        r#"<x-slot:icon><i>Icon</i></x-slot:icon>Home</x-bc-sidebar.item></x-bc-sidebar.group></x-bc-sidebar>"#,
        r#"<x-bc-command id="command"><div role="menuitem">Custom command</div></x-bc-command>"#,
        r#"<x-bc-command-dialog id="palette" :open="true" :close-on-overlay-click="false" onclick="bad()">Custom palette</x-bc-command-dialog>"#,
        r#"<x-bc-toaster align="center" :toasts="toasts" class="floating"><x-bc-toast category="error" title="ignored" :close-button="false">"#,
        r#"<x-slot:icon><em>Badge</em></x-slot:icon><x-slot:title><b>Oops</b></x-slot:title>"#,
        r#"<x-slot:description><small>Retry now</small></x-slot:description><span>Details</span>"#,
        r#"<x-slot:action><button type="button">Retry</button></x-slot:action><x-slot:cancel><button type="button">Dismiss</button></x-slot:cancel>"#,
        r#"</x-bc-toast></x-bc-toaster>"#,
    ), ValueMap::from([
            ("toasts".into(), Value::Json(&json!([{"title":"Saved"}]))),
            ("tablist".into(), Value::Json(&json!({"aria-orientation":"vertical"}))),
        ]))?;
    contains(
        &html,
        &[
            "<b>Actions</b>",
            r#"href="/help?a=1&amp;b=2" aria-disabled="true"><em>Help</em>"#,
            r#"<div role="menuitem">More</div>"#,
            r#"aria-orientation="vertical""#,
            r#"aria-controls="general-panel" aria-selected="true" tabindex="0""#,
            r#"tabindex="-1" disabled="disabled">Advanced"#,
            r#"aria-labelledby="general" tabindex="-1"><em>Panel</em>"#,
            r#"<div class="tabs" id="direct"><nav role="tablist">"#,
            r#"data-side="right" aria-hidden="true" inert="inert""#,
            r#"data-breakpoint="920" data-initial-open="false" data-initial-mobile-open="true""#,
            "<header><b>Header</b></header>",
            "<footer><i>Footer</i></footer>",
            r#"aria-labelledby="pages"><h3 id="pages">Pages</h3>"#,
            r#"aria-current="page"><i>Icon</i><span>Home</span>"#,
            icons::SEARCH,
            r#"<div role="menuitem">Custom command</div>"#,
            r#"aria-label="Command menu" open="open"><div class="command">"#,
            "Custom palette",
            r#"<ol id="toaster" class="toaster floating" role="list" aria-label="Notifications" data-align="center""#,
            "<h2>Saved</h2>",
            icons::SUCCESS,
            r#"role="alert" aria-atomic="true"><em>Badge</em><section><h2><b>Oops</b></h2>"#,
            "<p><small>Retry now</small></p><span>Details</span></section>",
            r#"<footer><button type="button">Retry</button><button type="button">Dismiss</button></footer>"#,
        ],
    );
    for absent in ["ignored", "data-bc-backdrop-close", "onclick"] {
        assert!(!html.contains(absent), "{html}");
    }
    Ok(())
}

#[test]
fn escapes_data_and_never_targets_missing_tab_panels_or_runs_toast_handlers() -> Result<()> {
    let tabs = json!([
        {"tab":"<b>With panel</b>","panel":"<i>Panel</i>","tab_attrs":{"aria-disabled":"true"}},
        {"tab":"Empty","panel":"","tab_attrs":{"ARIA-CONTROLS":"spoofed"}},
        {"tab":"Missing"}
    ]);
    let items = json!([{"label":"<p>Text</p>","icon":"<svg></svg>","keywords":"\"quoted\"",
        "shortcut":"<kbd>X</kbd>", "href":"/x?a=1&b=2"}]);
    let action = json!({"label":"<i>Retry</i>","onclick":"bad()"});
    let cancel = json!({"label":"Open","url":"/cancel?good=1&safe=2","onclick":"also_bad()"});
    let html = blade()?.render_str(concat!(
        r#"<x-bc-tabs id="safe" :tabsets="tabs" />"#,
        r#"<x-bc-command id="cmd" :items="items" />"#,
        r#"<x-bc-sidebar id="nav" header="<em>Header</em>" footer="<em>Footer</em>" />"#,
        r#"<x-bc-toast category="loading" title="<p>Working</p>" :action="action" :cancel="cancel" :close-button="false" />"#,
    ), ValueMap::from([
        ("tabs".into(), Value::Json(&tabs)), ("items".into(), Value::Json(&items)),
        ("action".into(), Value::Json(&action)), ("cancel".into(), Value::Json(&cancel)),
    ]))?;
    contains(
        &html,
        &[
            r#"aria-controls="safe-panel-1" aria-selected="false" tabindex="-1" aria-disabled="true""#,
            "&lt;b&gt;With panel&lt;/b&gt;",
            "&lt;i&gt;Panel&lt;/i&gt;",
            "&lt;p&gt;Text&lt;/p&gt;",
            "&lt;svg&gt;&lt;/svg&gt;",
            r#"data-keywords="&quot;quoted&quot;""#,
            r#"data-shortcut="&lt;kbd&gt;X&lt;/kbd&gt;""#,
            r#"href="/x?a=1&amp;b=2""#,
            "<header>&lt;em&gt;Header&lt;/em&gt;</header>",
            "<footer>&lt;em&gt;Footer&lt;/em&gt;</footer>",
            "<h2>&lt;p&gt;Working&lt;/p&gt;</h2>",
            icons::SPINNER,
            r#"data-toast-action="data-toast-action">&lt;i&gt;Retry&lt;/i&gt;"#,
            r#"href="/cancel?good=1&amp;safe=2""#,
            "data-toast-cancel",
        ],
    );
    for absent in [
        "safe-panel-2",
        "safe-panel-3",
        "spoofed",
        "bad()",
        "onclick",
        "Close toast",
    ] {
        assert!(!html.contains(absent), "{html}");
    }
    Ok(())
}

#[test]
fn validates_ids_urls_attribute_names_and_choices() -> Result<()> {
    let env = blade()?;
    for component in [
        "dropdown-menu",
        "tabs",
        "tabs.tab",
        "tabs.panel",
        "sidebar",
        "command",
        "command-dialog",
    ] {
        for props in ["", r#"id="""#, r#"id="two words""#] {
            let template = format!(r#"<x-bc-{component} {props} labelled-by="valid" />"#);
            let result = env.render_str(&template, Default::default());
            assert!(
                matches!(result, Err(error) if error.kind == ErrorKind::Render),
                "{template}"
            );
        }
    }
    for template in [
        r#"<x-bc-tabs.tab id="ok" controls="bad id" />"#,
        r#"<x-bc-tabs.panel id="ok" labelled-by="bad id" />"#,
        r#"<x-bc-sidebar.group id="bad id" label="Nav" />"#,
        r#"<x-bc-toaster id="bad id" />"#,
        r#"<x-bc-toaster align="left" />"#,
        r#"<x-bc-toast category="notification" />"#,
        r#"<x-bc-sidebar id="ok" side="up" />"#,
        r#"<x-bc-dropdown-menu.item href="javascript:bad" />"#,
        r#"<x-bc-sidebar.item href="//host/path" />"#,
    ] {
        let result = env.render_str(template, Default::default());
        assert!(
            matches!(&result, Err(error) if error.kind == ErrorKind::Render),
            "{template}: {result:?}"
        );
    }
    for (template, data, message) in [
        (
            r#"<x-bc-dropdown-menu id="ok" :items="data" />"#,
            json!([{"url":"javascript:bad"}]),
            "unsafe or empty URL",
        ),
        (
            r#"<x-bc-sidebar id="ok" :menu="data" />"#,
            json!([{"href":"//host/path"}]),
            "unsafe or empty URL",
        ),
        (
            r#"<x-bc-command id="ok" :items="data" />"#,
            json!([{"url":"javascript:bad"}]),
            "unsafe or empty URL",
        ),
        (
            r#"<x-bc-toast :action="data" />"#,
            json!({"href":"javascript:bad"}),
            "unsafe or empty URL",
        ),
        (
            r#"<x-bc-toaster :toasts="data" />"#,
            json!([{"cancel":{"url":"javascript:bad"}}]),
            "unsafe or empty URL",
        ),
        (
            r#"<x-bc-dropdown-menu id="ok" :trigger-attrs="data" />"#,
            json!({"id":"changed"}),
            "cannot replace a component ID",
        ),
        (
            r#"<x-bc-command-dialog id="ok" :dialog-attrs="data" />"#,
            json!({"OnPointerDown":"bad"}),
            "disallowed secondary attribute",
        ),
        (
            r#"<x-bc-tabs id="ok" :tabsets="data" />"#,
            json!([{"tab":"A","tab_attrs":{"onfocus":"bad"}}]),
            "disallowed secondary attribute",
        ),
        (
            r#"<x-bc-sidebar id="ok" :content-attrs="data" />"#,
            json!({"srcdoc":"bad"}),
            "disallowed secondary attribute",
        ),
    ] {
        let result = env.render_str(template, ValueMap::from([("data".into(), Value::Json(&data))]));
        assert!(
            matches!(&result, Err(error) if error.kind == ErrorKind::Render && error.message.contains(message)),
            "{template}: {result:?}"
        );
    }
    Ok(())
}

#[test]
fn enforces_global_item_and_depth_budgets() -> Result<()> {
    let env = blade()?;
    let huge_group = json!([{"type":"group", "items": vec![json!({"type":"separator"}); MAX_ITEMS]}]);
    let mut deep = json!([{"label":"Leaf"}]);
    for _ in 0..=MAX_DEPTH {
        deep = json!([{"type":"group","items":deep}]);
    }
    for template in [
        r#"<x-bc-dropdown-menu id="ok" :items="data" />"#,
        r#"<x-bc-sidebar id="ok" :menu="data" />"#,
        r#"<x-bc-command id="ok" :items="data" />"#,
        r#"<x-bc-command-dialog id="ok" :items="data" />"#,
    ] {
        for data in [&huge_group, &deep] {
            let result = env.render_str(template, ValueMap::from([("data".into(), Value::Json(data))]));
            assert!(
                matches!(&result, Err(error) if error.kind == ErrorKind::Limit),
                "{template}: {result:?}"
            );
        }
    }
    let too_many = Json::Array(vec![json!({}); MAX_ITEMS + 1]);
    for template in [
        r#"<x-bc-tabs id="ok" :tabsets="data" />"#,
        r#"<x-bc-toaster :toasts="data" />"#,
    ] {
        let result = env.render_str(
            template,
            ValueMap::from([("data".into(), Value::Json(&too_many))]),
        );
        assert!(
            matches!(&result, Err(error) if error.kind == ErrorKind::Limit),
            "{template}: {result:?}"
        );
    }
    Ok(())
}

#[test]
fn plain_text_mode_escapes_rich_slots_and_data_attrs_merge_with_template_attrs() -> Result<()> {
    let env = register(Environment::builder(MemoryLoader::new()).plain_text(true))?.build();
    let attrs = json!({"class":"from-map","data-note":"<ok> &lt;"});
    let html = env.render_str(
        concat!(
            r#"<x-bc-dropdown-menu id="escape" class="from-blade" :main-attrs="attrs">"#,
            r#"<x-slot:trigger><b>Trigger</b></x-slot:trigger><i>Item</i></x-bc-dropdown-menu>"#,
            r#"<x-bc-toast><x-slot:icon><i>Icon</i></x-slot:icon><x-slot:action><button>Act</button></x-slot:action></x-bc-toast>"#,
        ),
        ValueMap::from([("attrs".into(), Value::Json(&attrs))]),
    )?;
    contains(
        &html,
        &[
            r#"class="dropdown-menu from-map from-blade""#,
            r#"data-note="&lt;ok&gt; &amp;lt;""#,
            "&lt;b&gt;Trigger&lt;/b&gt;",
            "&lt;i&gt;Item&lt;/i&gt;",
            "&lt;i&gt;Icon&lt;/i&gt;",
            "&lt;button&gt;Act&lt;/button&gt;",
        ],
    );
    Ok(())
}

#[test]
fn data_tabs_select_an_enabled_tab_and_show_only_its_panel() -> Result<()> {
    let env = blade()?;
    let tabs = json!([
        {"tab":"One","panel":"First","tab_attrs":{"DiSaBlEd":"disabled"}},
        {"tab":"Two","panel":"Second","tab_attrs":{"dIsAbLeD":false,"Aria-Controls":null,"ARIA-SELECTED":false,"TABINDEX":null},
            "panel_attrs":{"Hidden":true,"ARIA-LABELLEDBY":null}},
        {"tab":"Three","panel":"Third","tab_attrs":{"disabled":null},
            "panel_attrs":{"Hidden":null}},
        {"tab":"Four","panel":"Fourth","tab_attrs":{"Aria-Disabled":"true"}},
    ]);
    let disabled = json!([
        {"tab":"One","panel":"First","tab_attrs":{"Disabled":true}},
        {"tab":"Two","panel":"Second","tab_attrs":{"Aria-Disabled":true}},
    ]);
    let empty = json!([]);
    for (tabs, requested, expected) in [
        (&tabs, None, Some(2)),
        (&tabs, Some(0), Some(2)),
        (&tabs, Some(99), Some(2)),
        (&tabs, Some(4), Some(2)),
        (&tabs, Some(3), Some(3)),
        (&disabled, Some(1), None),
        (&empty, Some(1), None),
    ] {
        let markup = env.render_str(
            r#"<x-basecoat::tabs id="picker" :tabsets="tabs" :default-tab-index="requested" />"#,
            ValueMap::from([
                ("tabs".into(), Value::Json(tabs)),
                ("requested".into(), requested.map_or(Value::Null, Value::Int)),
            ]),
        )?;
        let root = html::parse(&markup).unwrap_or_else(|error| panic!("{error}"));
        let buttons = root.elements().filter(|el| el.attr("role") == Some("tab"));
        let panels = root.elements().filter(|el| el.attr("role") == Some("tabpanel"));
        let count = tabs.as_array().map_or(0, Vec::len);
        assert_eq!(
            root.elements()
                .filter(|el| el.attr("role") == Some("tab"))
                .count(),
            count,
            "{markup}"
        );
        assert_eq!(
            root.elements()
                .filter(|el| el.attr("role") == Some("tabpanel"))
                .count(),
            count,
            "{markup}"
        );
        for (index, (button, panel)) in buttons.zip(panels).enumerate() {
            let active = Some(index + 1) == expected;
            assert_eq!(
                button.attr("aria-selected"),
                Some(if active { "true" } else { "false" }),
                "{markup}"
            );
            assert_eq!(
                button.attr("tabindex"),
                Some(if active { "0" } else { "-1" }),
                "{markup}"
            );
            assert_eq!(panel.attr("hidden").is_none(), active, "{markup}");
            assert_eq!(button.attr("aria-controls"), panel.attr("id"));
            assert_eq!(panel.attr("aria-labelledby"), button.attr("id"));
        }
    }
    Ok(())
}

#[test]
fn command_dialog_ignores_mixed_case_and_null_backdrop_overrides() -> Result<()> {
    let env = blade()?;
    for (close, override_value) in [(true, Json::Null), (false, json!("true"))] {
        let attrs =
            json!({"DATA-BC-BACKDROP-CLOSE":override_value,"OPEN":null,"ID":null,"data-testid":"palette"});
        let markup = env.render_str(
            r#"<x-basecoat::command-dialog id="palette" :open="true" :close-on-overlay-click="close" :dialog-attrs="attrs" />"#,
            ValueMap::from([("attrs".into(), Value::Json(&attrs)), ("close".into(), Value::Bool(close))]),
        )?;
        let root = html::parse(&markup).unwrap_or_else(|error| panic!("{error}"));
        let dialog = root
            .elements()
            .find(|el| el.tag == "dialog")
            .unwrap_or_else(|| panic!("missing dialog in {markup}"));
        assert_eq!(dialog.attr("data-bc-backdrop-close"), close.then_some("true"));
        assert_eq!(dialog.attr("open"), Some("open"));
        assert_eq!(dialog.attr("id"), Some("palette"));
        assert_eq!(dialog.attr("data-testid"), Some("palette"));
    }
    Ok(())
}

#[test]
fn tabs_resolve_duplicate_case_disabled_keys_and_reject_init_markers() -> Result<()> {
    let env = blade()?;
    let tabsets = json!([
        {
            "tab": "Enabled After Case Override",
            "panel": "Visible body",
            "tab_attrs": { "DISABLED": true, "disabled": false }
        },
        {
            "tab": "Disabled After Case Override",
            "panel": "Hidden body",
            "tab_attrs": { "disabled": false, "DISABLED": true }
        }
    ]);
    let markup = env.render_str(
        r#"<x-basecoat::tabs id="case-tabs" :tabsets="tabsets" :default-tab-index="1" />"#,
        ValueMap::from([("tabsets".into(), Value::Json(&tabsets))]),
    )?;
    let root = html::parse(&markup).unwrap_or_else(|error| panic!("{error}"));
    let first_tab = root
        .elements()
        .find(|el| el.attr("id") == Some("case-tabs-tab-1"))
        .unwrap_or_else(|| panic!("missing first tab"));
    let first_panel = root
        .elements()
        .find(|el| el.attr("id") == Some("case-tabs-panel-1"))
        .unwrap_or_else(|| panic!("missing first panel"));
    assert_eq!(first_tab.attr("aria-selected"), Some("true"));
    assert_eq!(first_tab.attr("tabindex"), Some("0"));
    assert_eq!(first_tab.attr("disabled"), None);
    assert_eq!(first_panel.attr("hidden"), None);

    let second_tab = root
        .elements()
        .find(|el| el.attr("id") == Some("case-tabs-tab-2"))
        .unwrap_or_else(|| panic!("missing second tab"));
    assert_eq!(second_tab.attr("aria-selected"), Some("false"));
    assert_eq!(second_tab.attr("tabindex"), Some("-1"));
    assert!(second_tab.attr("disabled").is_some());

    let bad = json!({ "data-tabs-initialized": "true" });
    let err = env
        .render_str(
            r#"<x-basecoat::tabs id="bad-tabs" :main-attrs="bad" />"#,
            ValueMap::from([("bad".into(), Value::Json(&bad))]),
        )
        .err();
    assert!(matches!(err, Some(e) if e.kind == ErrorKind::Render));
    Ok(())
}

#[test]
fn command_dialog_manual_filter_is_opt_in_on_the_inner_command() -> Result<()> {
    let blade = blade()?;
    for (prop, expected) in [
        ("", None),
        ("manual-filter", Some("manual")),
        (r#":manual-filter="true""#, Some("manual")),
        (r#":manual-filter="false""#, None),
    ] {
        let template = format!(r#"<x-basecoat::command-dialog id="palette" {prop} :dialog-attrs="attrs" />"#);
        let attrs = json!({"data-filter": "manual"});
        let rendered =
            blade.render_str(&template, ValueMap::from([("attrs".into(), Value::Json(&attrs))]))?;
        let dom = html::parse(&rendered).unwrap_or_else(|error| panic!("{error}"));
        let command = dom.elements().find(|node| node.attr("class") == Some("command"));
        assert!(command.is_some(), "{rendered}");
        assert_eq!(command.and_then(|node| node.attr("data-filter")), expected);
    }
    Ok(())
}
