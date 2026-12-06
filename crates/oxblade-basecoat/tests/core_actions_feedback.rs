//! Exercise the Step 2a components through the public builder and safe HTML layer.

use indexmap::IndexMap;
use oxblade::{
    attributes::{AttributeBag, AttributeValue},
    engine::Environment,
    error::{ErrorKind, Result},
    extend::{ComponentContext, Output},
    loader::MemoryLoader,
    value::{Value, ValueMap},
};
use oxblade_basecoat::{
    Options, components,
    html::{
        AttrDefault::{Bool, Text},
        MAX_ITEMS, is_allowed_secondary_attr, merge_and_render_attributes, render_secondary_attrs,
        validate_attr_name, validate_id, validate_url,
    },
    register, register_with,
};
use serde_json::json;

// oxblade 0.3.4 generates an unused mutable binding for a prop-free component.
#[allow(unused_mut)]
mod app_button {
    use super::*;

    #[derive(serde::Deserialize, oxblade::Shape)]
    pub(super) struct AppButton {}

    #[oxblade::component("button")]
    impl AppButton {
        fn render(&self, _: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
            out.raw("<button>App component</button>")
        }
    }
}

fn blade() -> Result<Environment<MemoryLoader>> {
    Ok(register(Environment::builder(MemoryLoader::new()))?.build())
}

#[test]
fn aliases_and_application_components_are_distinct() -> Result<()> {
    let options = Options::new().namespace("ui").tag_namespace(Some("bc"));
    let builder =
        Environment::builder(MemoryLoader::new()).component(app_button::AppButton::OXBLADE_COMPONENT);
    let env = register_with(builder, &options)?.build();
    let output = env.render_str(
        concat!(
            "<x-basecoat::button>One</x-basecoat::button>",
            "<x-bc-button>Two</x-bc-button>",
            "<x-ui::button>Three</x-ui::button>",
            "<bc:button>Four</bc:button>",
            "<x-button />"
        ),
        Default::default(),
    )?;
    assert_eq!(
        output,
        concat!(
            r#"<button type="button" class="btn">One</button>"#,
            r#"<button type="button" class="btn">Two</button>"#,
            r#"<button type="button" class="btn">Three</button>"#,
            r#"<button type="button" class="btn">Four</button>"#,
            "<button>App component</button>"
        )
    );
    let registrations = components();
    assert_eq!(registrations.len(), 80);
    assert!(registrations.iter().all(|c| c.name.starts_with("basecoat::")));
    let unique: std::collections::BTreeSet<&str> = registrations.iter().map(|c| c.name).collect();
    assert_eq!(unique.len(), registrations.len());

    let builder = Environment::builder(MemoryLoader::new());
    let options = Options::new().prefix(None).tag_namespace(Some("bc"));
    let error = register_with(builder, &options).err();
    assert!(matches!(error, Some(error) if error.kind == ErrorKind::Render));
    Ok(())
}

#[test]
fn actions_render_expected_basecoat_markup() -> Result<()> {
    let env = blade()?;
    let html = env.render_str(
        concat!(
            r#"<x-bc-button href=" /account " variant="outline" size="sm-icon" class="custom"><x-slot:icon><i>+</i></x-slot:icon>Account</x-bc-button>"#,
            r#"<x-bc-button-group orientation="vertical"><b>Group</b></x-bc-button-group>"#,
            r#"<x-bc-toggle :pressed="true" variant="outline" size="sm">Bold</x-bc-toggle>"#,
            r#"<x-bc-toggle />"#,
            r#"<x-bc-toggle-group variant="outline" size="lg" orientation="vertical"><legend>Styles</legend></x-bc-toggle-group>"#,
            r#"<x-bc-theme-switcher side="top"><x-slot:light><b>Sunny</b></x-slot:light></x-bc-theme-switcher>"#
        ),
        Default::default(),
    )?;
    for expected in [
        r#"<a href="/account" class="btn custom" data-variant="outline" data-size="icon-sm"><i>+</i>Account</a>"#,
        r#"<div role="group" class="button-group" data-orientation="vertical"><b>Group</b></div>"#,
        r#"<button type="button" class="btn" data-variant="outline" data-size="sm" aria-pressed="true">Bold</button>"#,
        r#"<button type="button" class="btn" data-variant="ghost" aria-pressed="false"></button>"#,
        r#"<fieldset class="button-group" role="group" data-variant="outline" data-size="lg" data-orientation="vertical"><legend>Styles</legend></fieldset>"#,
        r#"class="btn size-8" data-variant="outline" data-size="icon" aria-label="Toggle dark mode" data-tooltip="Toggle dark mode" data-side="top" data-bc-theme-toggle="data-bc-theme-toggle""#,
        r#"<span class="hidden dark:block"><b>Sunny</b></span><span class="block dark:hidden"><svg aria-hidden="true""#,
    ] {
        assert!(html.contains(expected), "missing {expected} in {html}");
    }
    assert!(!html.contains("onclick"));
    Ok(())
}

#[test]
fn feedback_renders_expected_basecoat_markup() -> Result<()> {
    let env = blade()?;
    let html = env.render_str(
        concat!(
            r#"<x-bc-alert variant="destructive" title="Ignored"><x-slot:icon><svg></svg></x-slot:icon><x-slot:title><em>Warning</em></x-slot:title>Try again</x-bc-alert>"#,
            r#"<x-bc-alert title="Fallback" description="Description"><x-slot:title></x-slot:title></x-bc-alert>"#,
            r#"<x-bc-badge>New</x-bc-badge>"#,
            r#"<x-bc-badge href="/tags" variant="outline">Tags</x-bc-badge>"#,
            r#"<x-bc-progress :value="15" :min="10" :max="30" label="Upload" />"#,
            r#"<x-bc-skeleton class="size-8" />"#,
            r#"<x-bc-spinner class="size-4" />"#,
            r#"<x-bc-empty title="Nothing yet" description="Create something"><x-slot:media><svg></svg></x-slot:media><p>Body</p><x-slot:actions><a href="/new">New</a></x-slot:actions></x-bc-empty>"#,
            r#"<x-bc-marker variant="separator" label="Saved"><x-slot:icon><svg></svg></x-slot:icon></x-bc-marker>"#
        ),
        Default::default(),
    )?;
    for expected in [
        r#"<div class="alert" role="alert" data-variant="destructive"><svg></svg><h2><em>Warning</em></h2><section>Try again</section></div>"#,
        r#"<div class="alert" role="status"><h2>Fallback</h2><section>Description</section></div>"#,
        r#"<span class="badge">New</span>"#,
        r#"<a class="badge" href="/tags" data-variant="outline">Tags</a>"#,
        r#"<div class="progress" role="progressbar" aria-label="Upload" aria-valuenow="15" aria-valuemin="10" aria-valuemax="30"><span style="width: 25%"></span></div>"#,
        r#"<div class="skeleton size-8" aria-hidden="true"></div>"#,
        r#"<svg role="status" aria-label="Loading" class="animate-spin size-4" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24""#,
        r#"<section class="empty"><header><figure><svg></svg></figure><h3>Nothing yet</h3><p>Create something</p></header><section><p>Body</p><a href="/new">New</a></section></section>"#,
        r#"<div class="marker" role="status" data-variant="separator"><svg></svg><span>Saved</span></div>"#,
    ] {
        assert!(html.contains(expected), "missing {expected} in {html}");
    }
    assert!(!html.contains("Ignored"));
    assert!(!html.contains("lucide"));
    let invalid = env.render_str(r#"<x-bc-progress :min="5" :max="5" />"#, Default::default());
    assert!(matches!(invalid, Err(error) if error.kind == ErrorKind::Render));
    Ok(())
}

#[test]
fn trusted_framework_attributes_forward_without_consuming_bindings() -> Result<()> {
    let html = blade()?.render_str(
        r#"<x-bc-button type="submit" class="custom" ::class="{ active: open }" @click="toggle()" v-model="choice" x-data="{}" x-on:click="run()" wire:click="save" hx-get="/preview" :disabled="true" :hidden="false" :aria-expanded="false" />"#,
        Default::default(),
    )?;
    for expected in [
        r#"type="submit""#,
        r#"class="btn custom""#,
        r#":class="{ active: open }""#,
        r#"@click="toggle()""#,
        r#"v-model="choice""#,
        r#"x-data="{}""#,
        r#"x-on:click="run()""#,
        r#"wire:click="save""#,
        r#"hx-get="/preview""#,
        r#"disabled="disabled""#,
        r#"aria-expanded="false""#,
    ] {
        assert!(html.contains(expected), "missing {expected} in {html}");
    }
    assert!(!html.contains("hidden"));
    Ok(())
}

#[test]
fn props_and_plain_text_slots_are_escaped() -> Result<()> {
    let mut data = ValueMap::new();
    data.insert(
        "payload".into(),
        Value::string(r#""><img src=x onerror=alert(1)>"#),
    );
    let template = concat!(
        r#"<x-bc-alert :title="payload" :description="payload" />"#,
        r#"<x-bc-theme-switcher :label="payload" />"#,
        r#"<x-bc-alert><x-slot:title><i>{{ payload }}</i></x-slot:title><b>{{ payload }}</b></x-bc-alert>"#
    );
    let html = blade()?.render_str(template, data.clone())?;
    assert!(html.contains(r#"<h2>&quot;&gt;&lt;img src=x onerror=alert(1)&gt;</h2>"#));
    assert!(html.contains(r#"aria-label="&quot;&gt;&lt;img src=x onerror=alert(1)&gt;""#));
    assert!(html.contains(r#"<h2><i>&quot;&gt;&lt;img src=x onerror=alert(1)&gt;</i></h2>"#));
    assert!(!html.contains("<img"));

    let env = register(Environment::builder(MemoryLoader::new()).plain_text(true))?.build();
    let html = env.render_str(template, data)?;
    assert!(html.contains(r#"<h2>&lt;i&gt;&quot;&gt;&lt;img src=x onerror=alert(1)&gt;&lt;/i&gt;</h2>"#));
    assert!(
        html.contains(
            r#"<section>&lt;b&gt;&quot;&gt;&lt;img src=x onerror=alert(1)&gt;&lt;/b&gt;</section>"#
        )
    );
    Ok(())
}

#[test]
fn url_policy_is_applied_to_props_and_final_merged_attributes() -> Result<()> {
    let env = blade()?;
    for unsafe_url in [
        "javascript:alert(1)",
        "JaVaScRiPt:alert(1)",
        "vbscript:run",
        "data:text/html,test",
        " //evil.example",
        "/\\evil.example",
        "java\tscript:run",
    ] {
        assert!(validate_url(unsafe_url).is_err(), "{unsafe_url}");
        let mut data = ValueMap::new();
        data.insert("url".into(), Value::string(unsafe_url));
        for template in [
            r#"<x-bc-button :href="url" />"#,
            r#"<x-bc-badge :href="url" />"#,
            r#"<x-bc-button :action="url" />"#,
            r#"<x-bc-button :SRC="url" />"#,
        ] {
            let error = env.render_str(template, data.clone()).err();
            assert!(
                matches!(error, Some(error) if error.kind == ErrorKind::Render),
                "{template}: {unsafe_url}"
            );
        }
    }
    for safe in [
        "/foo",
        "./foo",
        "../foo",
        "#hash",
        "?q=1",
        "plain",
        "foo/path:part",
        "HTTPS://example.test",
        "mailto:a@example.test",
        "tel:123",
    ] {
        assert_eq!(validate_url(safe)?, safe);
    }
    let defaults = [("href", Text("javascript:run"))];
    let bag = AttributeBag::new(IndexMap::from([("HREF".into(), AttributeValue::from(" /safe "))]));
    assert_eq!(merge_and_render_attributes(&bag, &defaults)?, r#"HREF="/safe""#);
    let html = env.render_str(
        r#"<x-bc-button action="jav&#x61;script&#58;run" />"#,
        Default::default(),
    )?;
    assert!(html.contains(r#"action="jav&amp;#x61;script&amp;#58;run""#));
    let mut data = ValueMap::new();
    data.insert("url".into(), Value::string("/path?a=1&b=2"));
    let html = env.render_str(r#"<x-bc-button :action="url" />"#, data)?;
    assert!(html.contains(r#"action="/path?a=1&amp;b=2""#));
    Ok(())
}

#[test]
fn secondary_maps_have_one_escaped_value_per_allowed_name() -> Result<()> {
    let values = IndexMap::from([
        ("CLASS".into(), json!("caller")),
        ("style".into(), json!("color: blue")),
        ("aria-expanded".into(), json!(false)),
        ("disabled".into(), json!(false)),
        ("required".into(), json!(true)),
        ("id".into(), json!("own")),
        ("data-name".into(), json!(r#"&quot;" <tag>"#)),
        ("href".into(), json!(" /safe?a=1&b=2 ")),
    ]);
    let defaults = [
        ("class", Text("btn")),
        ("style", Text("color: red")),
        ("disabled", Bool(true)),
        ("id", Text("default")),
        ("href", Text("data:text/html,blocked")),
    ];
    let html = render_secondary_attrs(&values, &defaults)?;
    assert_eq!(
        html,
        r#"CLASS="btn caller" style="color: red; color: blue;" id="own" href="/safe?a=1&amp;b=2" aria-expanded="false" required="required" data-name="&amp;quot;&quot; &lt;tag&gt;""#
    );

    for name in [
        "onclick",
        "ONERROR",
        "srcdoc",
        "formaction",
        "formAction",
        "action",
        "bad name",
        "x/y",
        "x=y",
        "x\"y",
        "x'y",
        "x<y",
        "x>y",
        "@click",
    ] {
        assert!(
            render_secondary_attrs(&IndexMap::from([(name.into(), json!("x"))]), &[]).is_err(),
            "{name}"
        );
    }
    for value in [json!([1]), json!({"a": 1})] {
        assert!(render_secondary_attrs(&IndexMap::from([("data-value".into(), value)]), &[]).is_err());
    }
    assert!(
        render_secondary_attrs(
            &IndexMap::from([("SRC".into(), json!("data:text/html,test"))]),
            &[]
        )
        .is_err()
    );
    let oversized = (0..=MAX_ITEMS)
        .map(|key| (format!("data-{key}"), json!(true)))
        .collect();
    assert!(matches!(render_secondary_attrs(&oversized, &[]), Err(error) if error.kind == ErrorKind::Limit));

    let false_style = IndexMap::from([("style".into(), json!(false))]);
    assert_eq!(render_secondary_attrs(&false_style, &[])?, "");
    assert_eq!(validate_id("m-1")?, "m-1");
    for id in ["", "tab 1", "tab\u{7f}", &"a".repeat(257)] {
        assert!(validate_id(id).is_err());
    }
    assert!(validate_attr_name("").is_err());
    assert!(validate_attr_name("data-\nname").is_err());
    Ok(())
}

#[test]
fn secondary_maps_reject_framework_behavior_hooks() {
    for name in [
        "data-hx-get",
        "DATA-HX-POST",
        "Data-Hx-Post",
        "data-bc-dialog-open",
        "DATA-BC-THEME-TOGGLE",
    ] {
        assert!(!is_allowed_secondary_attr(name), "{name}");
        let result = render_secondary_attrs(&IndexMap::from([(name.into(), json!("x"))]), &[]);
        assert!(
            matches!(result, Err(error) if error.kind == ErrorKind::Render),
            "{name}"
        );
    }
    for name in ["data-testid", "DATA-HX", "aria-label"] {
        assert!(is_allowed_secondary_attr(name), "{name}");
    }
}
