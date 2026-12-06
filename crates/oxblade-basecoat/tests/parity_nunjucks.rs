//! Structural comparisons with the checked-in Basecoat 1.3.0 / Nunjucks 3.2.4 oracle.
//! See support/html.rs for the dependency-free tokenizer and DOM shared by the acceptance tests.

#[path = "support/html.rs"]
mod html;

use html::{Element, Node, parse};
use oxblade::{
    engine::Environment,
    loader::MemoryLoader,
    value::{Value, ValueMap},
};
use oxblade_basecoat::register;
use serde::Deserialize;
use serde_json::{Value as Json, json};

#[derive(Deserialize)]
struct Oracle {
    basecoat_version: String,
    nunjucks_version: String,
    #[serde(rename = "macro")]
    component: String,
    cases: Vec<Case>,
}

#[derive(Deserialize)]
struct Case {
    id: String,
    input: serde_json::Map<String, Json>,
    caller: Option<String>,
    html: String,
}

fn render_case(env: &Environment<MemoryLoader>, component: &str, case: &Case) -> String {
    let mut template = format!("<x-basecoat::{component}");
    let mut data = ValueMap::new();
    let mut slots = String::new();
    for (name, value) in &case.input {
        let trusted_slot = matches!(
            (component, name.as_str()),
            ("dialog", "footer") | ("sidebar", "header" | "footer")
        );
        if trusted_slot {
            let markup = value
                .as_str()
                .unwrap_or_else(|| panic!("{name} must be fixture markup"));
            slots.push_str(&format!("<x-slot:{name}>{markup}</x-slot:{name}>"));
        } else {
            template.push_str(&format!(r#" :{}="{name}""#, name.replace('_', "-")));
            data.insert(name.clone(), Value::Json(value));
        }
    }
    let caller = case.caller.as_deref().unwrap_or_default();
    template.push_str(&format!(">{slots}{caller}</x-basecoat::{component}>"));
    env.render_str(&template, data)
        .unwrap_or_else(|err| panic!("{component}/{}: {err}", case.id))
}

fn normalize(element: &mut Element, context: &str) {
    if element.tag == "svg" {
        assert_eq!(
            element.attr("aria-hidden"),
            Some("true"),
            "{context}: {element:?}"
        );
        // Artwork differs, but the SVG's position and decorative semantics must match.
        element.attrs.retain(|name, _| name == "aria-hidden");
        element.children.clear();
        return;
    }
    if let Some(classes) = element.attrs.get_mut("class") {
        let mut tokens: Vec<_> = classes.split_ascii_whitespace().collect();
        tokens.sort_unstable();
        tokens.dedup();
        *classes = tokens.join(" ");
        if classes.is_empty() {
            element.attrs.remove("class");
        }
    }
    for (name, value) in &mut element.attrs {
        if matches!(
            name.as_str(),
            "open"
                | "disabled"
                | "hidden"
                | "data-popover"
                | "data-clear"
                | "data-toast-action"
                | "data-toast-cancel"
        ) {
            value.clear();
        }
    }
    element.children.retain_mut(|node| match node {
        Node::Element(child) => {
            normalize(child, context);
            true
        }
        Node::Text(text) => {
            // Nunjucks places some labels on their own indented line. Only remove
            // layout whitespace that includes a line break, and never touch inner text.
            let start = text.trim_start_matches(|c: char| c.is_ascii_whitespace());
            let end = text.trim_end_matches(|c: char| c.is_ascii_whitespace());
            let from = if text[..text.len() - start.len()].contains('\n') {
                text.len() - start.len()
            } else {
                0
            };
            let to = if text[end.len()..].contains('\n') {
                end.len()
            } else {
                text.len()
            };
            *text = text.get(from..to).unwrap_or_default().to_owned();
            !text.is_empty()
        }
    });
}

const POINTER_DOWN: &str = "this.dataset.backdropPress = event.target === this";
const BACKDROP_CLICK: &str =
    "if (event.target === this && this.dataset.backdropPress === 'true') this.close()";

fn replace_attr(element: &mut Element, name: &str, old: &str, replacement: (&str, &str)) {
    assert_eq!(element.attrs.remove(name).as_deref(), Some(old));
    let (name, value) = replacement;
    assert!(element.attrs.insert(name.into(), value.into()).is_none());
}

fn adapt_oracle(element: &mut Element, parent: &str, component: &str, case: &Case) {
    if matches!(component, "dialog" | "command-dialog") {
        let id = case.input["id"]
            .as_str()
            .unwrap_or_else(|| panic!("{component} requires a fixture id"));
        if element.tag == "dialog" && case.input.get("close_on_overlay_click") != Some(&Json::Bool(false)) {
            assert_eq!(
                element.attrs.remove("onpointerdown").as_deref(),
                Some(POINTER_DOWN)
            );
            replace_attr(
                element,
                "onclick",
                BACKDROP_CLICK,
                ("data-bc-backdrop-close", "true"),
            );
        }
        if component == "dialog" && element.tag == "button" {
            if parent == "#fragment" {
                replace_attr(
                    element,
                    "onclick",
                    &format!("document.getElementById('{id}').showModal()"),
                    ("data-bc-dialog-open", id),
                );
            } else if element.attr("aria-label") == Some("Close dialog") {
                replace_attr(
                    element,
                    "onclick",
                    "this.closest('dialog').close()",
                    ("data-bc-dialog-close", "true"),
                );
            }
        }
    }

    if element.attr("id") == Some("empty-panel-tabs-tab-2")
        && component == "tabs"
        && case.id == "empty-panel-edge"
    {
        assert_eq!(
            element.attrs.remove("aria-controls").as_deref(),
            Some("empty-panel-tabs-panel-2"),
        );
    }

    // Only the oracle's known decorative icons may lack aria-hidden. The Blade
    // renderer must have it on every SVG, including these four kinds of icon.
    if element.tag == "svg"
        && matches!(
            (component, parent),
            ("select", "button") | ("dialog", "button") | ("command" | "command-dialog", "header")
        )
    {
        assert_eq!(element.attrs.insert("aria-hidden".into(), "true".into()), None);
    }

    // Select deliberately supplies the Basecoat outlined button styling when
    // the oracle renders a trigger with no classes.
    if component == "select" && element.tag == "button" && element.attr("aria-haspopup") == Some("listbox") {
        assert_eq!(
            element
                .attrs
                .insert("class".into(), "btn btn-outline".into())
                .as_deref(),
            Some("")
        );
        assert_eq!(
            element.attrs.insert("data-variant".into(), "outline".into()),
            None
        );
    }

    for node in &mut element.children {
        if let Node::Element(child) = node {
            adapt_oracle(child, &element.tag, component, case);
        }
    }
}

fn assert_dom(actual: &Element, expected: &Element, path: &str) {
    assert_eq!(actual.tag, expected.tag, "{path}: tag");
    assert_eq!(actual.attrs, expected.attrs, "{path}: attributes");
    assert_eq!(
        actual.children.len(),
        expected.children.len(),
        "{path}: child count"
    );
    for (index, (actual, expected)) in actual.children.iter().zip(&expected.children).enumerate() {
        let path = format!("{path}/{}[{index}]", expected_tag(expected));
        if let (Node::Element(actual), Node::Element(expected)) = (actual, expected) {
            assert_dom(actual, expected, &path);
        } else {
            assert_eq!(actual, expected, "{path}");
        }
    }
}

fn expected_tag(node: &Node) -> &str {
    match node {
        Node::Element(element) => &element.tag,
        Node::Text(_) => "#text",
    }
}

fn assert_no_inline_handlers(root: &Element) {
    for element in root.elements() {
        assert_eq!(element.attr("onclick"), None, "{element:?}");
        assert_eq!(element.attr("onpointerdown"), None, "{element:?}");
    }
}

fn compare_fixture(fixture: &str) {
    let oracle: Oracle =
        serde_json::from_str(fixture).unwrap_or_else(|err| panic!("invalid oracle fixture: {err}"));
    assert_eq!(oracle.nunjucks_version, "3.2.4");
    assert_eq!(oracle.basecoat_version, "1.3.0");
    assert!(!oracle.cases.is_empty());
    let component = oracle.component.replace('_', "-");
    let env = register(Environment::builder(MemoryLoader::new()))
        .unwrap_or_else(|err| panic!("could not register Basecoat: {err}"))
        .build();
    for case in oracle.cases {
        let context = format!("{component}/{}", case.id);
        let markup = render_case(&env, &component, &case);
        let mut actual = parse(&markup).unwrap_or_else(|err| panic!("{context}: Blade: {err}"));
        let mut expected = parse(&case.html).unwrap_or_else(|err| panic!("{context}: oracle: {err}"));
        assert_no_inline_handlers(&actual);
        adapt_oracle(&mut expected, "", &component, &case);
        normalize(&mut actual, &context);
        normalize(&mut expected, &context);
        assert_dom(&actual, &expected, &context);
    }
}

macro_rules! oracle_tests {
    ($($fixture:ident),+ $(,)?) => {$(
        #[test]
        fn $fixture() {
            compare_fixture(include_str!(concat!("../../../fixtures/nunjucks/", stringify!($fixture), ".json")));
        }
    )+};
}

oracle_tests!(
    combobox,
    command,
    command_dialog,
    dialog,
    dropdown_menu,
    popover,
    select,
    sidebar,
    tabs,
    toaster,
    toast
);

#[test]
fn toast_structured_handlers_are_never_emitted() {
    let env = register(Environment::builder(MemoryLoader::new()))
        .unwrap()
        .build();
    let action = json!({"label":"Retry","onclick":"retryFromData()"});
    let cancel = json!({"label":"Dismiss","onclick":"dismissFromData()"});
    let template = r#"<x-basecoat::toast :action="action" :cancel="cancel" />"#;
    let markup = env
        .render_str(
            template,
            ValueMap::from([
                ("action".into(), Value::Json(&action)),
                ("cancel".into(), Value::Json(&cancel)),
            ]),
        )
        .unwrap();
    let root = parse(&markup).unwrap();
    assert_no_inline_handlers(&root);
    for marker in ["data-toast-action", "data-toast-cancel"] {
        assert_eq!(root.elements().filter(|el| el.attr(marker).is_some()).count(), 1);
    }
    assert!(!markup.contains("retryFromData"));
    assert!(!markup.contains("dismissFromData"));
}

#[test]
fn tokenizer_rejects_case_insensitive_duplicates_even_inside_svg() {
    for (markup, name) in [
        (r#"<DIV ID=x id="y"></DIV>"#, "id"),
        (r#"<svg><path d='x' D='y'/></svg>"#, "d"),
        (r#"<input disabled DISABLED='disabled'>"#, "disabled"),
    ] {
        assert!(
            parse(markup)
                .unwrap_err()
                .contains(&format!("duplicate attribute {name:?}"))
        );
    }
}

#[test]
fn normalization_keeps_inline_text_and_quoted_attribute_contents() {
    let mut dom = parse(concat!(
        "<div title='a > b &amp; c'><span>A</span>  ",
        "<em>B</em> C &lt; D\n  <br><svg aria-hidden='true'><rect/><polyline/><line/></svg></div>",
    ))
    .unwrap();
    normalize(&mut dom, "tokenizer regression");
    let div = dom.elements().find(|el| el.tag == "div").unwrap();
    assert_eq!(div.attr("title"), Some("a > b & c"));
    assert_eq!(div.children[1], Node::Text("  ".into()));
    assert_eq!(div.children[3], Node::Text(" C < D".into()));
}
