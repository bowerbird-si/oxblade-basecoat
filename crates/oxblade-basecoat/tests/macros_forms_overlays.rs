//! Exercise the Basecoat form and overlay macros through Blade component rendering.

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
    caller: Option<String>,
    html: String,
}

fn render_case(env: &Environment<MemoryLoader>, component: &str, case: &Case) -> Result<String> {
    let mut data = ValueMap::new();
    let mut template = format!("<x-basecoat::{component}");
    for (name, value) in &case.input {
        if name != "footer" {
            template.push_str(&format!(r#" :{}="{name}""#, name.replace('_', "-")));
            data.insert(name.clone(), Value::Json(value));
        }
    }
    template.push('>');
    if let Some(footer) = case.input.get("footer").and_then(Json::as_str) {
        // Upstream accepts HTML in the footer prop. Here the same markup must be a slot.
        template.push_str(&format!("<x-slot:footer>{footer}</x-slot:footer>"));
    }
    template.push_str(case.caller.as_deref().unwrap_or_default());
    template.push_str(&format!("</x-basecoat::{component}>"));
    env.render_str(&template, data)
}

fn oracle(source: &str) -> Result<Oracle> {
    serde_json::from_str(source).map_err(|error| Error::new(ErrorKind::Render, error.to_string(), None))
}

#[test]
fn select_matches_upstream_items_and_payload() -> Result<()> {
    let fixtures = oracle(include_str!("../../../fixtures/nunjucks/select.json"))?;
    let env = blade()?;
    for case in &fixtures.cases {
        let html = render_case(&env, &fixtures.component, case)?;
        assert!(html.contains(r#"class="btn-outline btn""#));
        let shared: &[&str] = if case.id == "single-grouped" {
            &[
                r#"data-placeholder="Select a stage""#,
                r#"aria-labelledby="group-label-stage-select-items-1""#,
                r#"<div role="heading" id="group-label-stage-select-items-1">Pipeline</div>"#,
                r#"id="stage-select-items-1-2""#,
                r#"data-value="qualified""#,
                r#"value="qualified""#,
                r#"<span class="truncate">Qualified</span>"#,
                r#"role="separator""#,
            ]
        } else {
            &[
                r#"data-close-on-select="true""#,
                r#"aria-multiselectable="true""#,
                r#"value="[&quot;editor&quot;,&quot;reviewer&quot;]""#,
                r#"<span class="truncate">Editor, Reviewer</span>"#,
            ]
        };
        contains(&case.html, shared);
        contains(&html, shared);
        assert_eq!(
            html.matches(r#"aria-selected="true""#).count(),
            case.html.matches(r#"aria-selected="true""#).count()
        );
    }
    Ok(())
}

#[test]
fn select_supports_nested_data_and_composable_options() -> Result<()> {
    let env = blade()?;
    let items = json!([{"type":"group","label":"A & B","items":[{"type":"group","id":"second","label":"Second","items":[
        {"value":"a\"<","label":"<b>A</b>","attrs":{"class":"wide"}},
        {"value":"b","label":"Unavailable","disabled":true}
    ]}]}]);
    let selected = json!([{"value":"a\"<","label":"stale label"}]);
    let html = env.render_str(
        r#"<x-bc-select id="nested" format="object" :items="items" :selected="selected" class="inline">Ignored</x-bc-select>"#,
        ValueMap::from([("items".into(), Value::Json(&items)), ("selected".into(), Value::Json(&selected))]),
    )?;
    contains(
        &html,
        &[
            r#"class="select inline""#,
            r#"data-format="object""#,
            r#"aria-labelledby="second""#,
            r#"<div role="heading" id="second">Second</div>"#,
            r#"<div role="heading" id="group-label-nested-items-1">A &amp; B</div>"#,
            r#"data-value="a&quot;&lt;" aria-selected="true" class="wide">&lt;b&gt;A&lt;/b&gt;"#,
            r#"data-value="b" aria-disabled="true">Unavailable"#,
            r#"name="nested-value" value="{&quot;value&quot;:&quot;a\&quot;&lt;&quot;,&quot;label&quot;:&quot;&lt;b&gt;A&lt;/b&gt;&quot;}""#,
        ],
    );
    assert!(!html.contains("<b>"));
    assert!(!html.contains("Ignored"));

    let html = env.render_str(
        concat!(
            r#"<x-basecoat::select id="slots" selected="yes" :items="[]">"#,
            r#"<x-basecoat::select.group id="choices" label="Choices & more">"#,
            r#"<x-basecoat::select.option value="yes" :selected="true"><em>Yes</em></x-basecoat::select.option>"#,
            r#"<x-bc-select.option value="no" :disabled="true">No</x-bc-select.option>"#,
            r#"</x-basecoat::select.group></x-basecoat::select>"#,
        ),
        Default::default(),
    )?;
    contains(
        &html,
        &[
            r#"aria-labelledby="choices"><div role="heading" id="choices">Choices &amp; more</div>"#,
            r#"role="option" data-value="yes" aria-selected="true"><em>Yes</em></div>"#,
            r#"role="option" data-value="no" aria-disabled="true">No</div>"#,
            r#"name="slots-value" value="yes""#,
        ],
    );
    Ok(())
}

#[test]
fn combobox_matches_upstream_single_clear_and_chip_inputs() -> Result<()> {
    let env = blade()?;
    let fixtures = oracle(include_str!("../../../fixtures/nunjucks/combobox.json"))?;
    for case in &fixtures.cases {
        let html = render_case(&env, &fixtures.component, case)?;
        let shared: &[&str] = match case.id.as_str() {
            "single-basic" => &[
                r#"aria-controls="fruit-combo-listbox""#,
                r#"class="combobox-trigger-icon""#,
            ],
            "single-clear-auto-highlight" => &[
                r#"class="combobox w-64""#,
                r#"data-testid="owner-box""#,
                r#"data-auto-highlight="true""#,
                r#"aria-label="Clear selection""#,
                r#"aria-label="Open suggestions""#,
                r#"aria-controls="owner-combo-listbox""#,
            ],
            _ => &[r#"aria-multiselectable="true""#, r#"data-close-on-select="true""#],
        };
        contains(&case.html, shared);
        contains(&html, shared);
        if let Some(caller) = &case.caller {
            assert!(html.contains(caller));
        }
        let value = match case.id.as_str() {
            "single-basic" => "apple",
            "single-clear-auto-highlight" => "",
            _ => "[&quot;rust&quot;,&quot;blade&quot;]",
        };
        assert!(case.html.contains(&format!("value='{value}'")));
        assert!(html.contains(&format!(r#"value="{value}""#)));
    }

    let selected = json!([{"value":"x's","label":"<b>X</b>"}, "plain"]);
    let input = json!({"class":"compact","aria-label":"Tags"});
    let html = env.render_str(
        r#"<x-bc-combobox id="chips" format="object" :multiple="true" :clear="true" :selected="selected" :input-attrs="input" />"#,
        ValueMap::from([("selected".into(), Value::Json(&selected)), ("input".into(), Value::Json(&input))]),
    )?;
    contains(
        &html,
        &[
            r#"aria-label="Tags""#,
            r#"class="compact""#,
            r#"value="[{&quot;value&quot;:&quot;x&#039;s&quot;,&quot;label&quot;:&quot;&lt;b&gt;X&lt;/b&gt;&quot;},{&quot;value&quot;:&quot;plain&quot;,&quot;label&quot;:&quot;plain&quot;}]""#,
        ],
    );
    assert!(!html.contains("data-clear"));
    assert!(!html.contains("name="));
    Ok(())
}

#[test]
fn dialog_matches_upstream_sections_and_uses_csp_hooks() -> Result<()> {
    let env = blade()?;
    let fixtures = oracle(include_str!("../../../fixtures/nunjucks/dialog.json"))?;
    for case in &fixtures.cases {
        let html = render_case(&env, &fixtures.component, case)?;
        if case.id == "full-with-trigger-and-footer" {
            let shared = [
                r#"aria-labelledby="edit-profile-title""#,
                r#"aria-describedby="edit-profile-description""#,
                r#"<h2 id="edit-profile-title">Edit profile</h2>"#,
                r#"<p id="edit-profile-description">Update your account details.</p>"#,
                r#"class="space-y-4""#,
                r#"class="gap-2""#,
                r#"data-section="hdr""#,
                r#"aria-label="Close dialog""#,
            ];
            contains(&case.html, &shared);
            contains(&html, &shared);
            contains(
                &html,
                &[
                    r#"data-bc-dialog-open="edit-profile""#,
                    r#"data-bc-backdrop-close="true""#,
                    r#"data-bc-dialog-close="true""#,
                    icons::CLOSE,
                    r#"<footer class="gap-2"><button type="button" class="btn">Save</button></footer>"#,
                ],
            );
        } else {
            contains(
                &html,
                &[
                    r#"open="open""#,
                    r#"<h2 id="locked-modal-title">Confirm deletion</h2>"#,
                ],
            );
            assert!(!html.contains("data-bc-backdrop-close"));
            assert!(!html.contains("data-bc-dialog-close"));
            assert!(!html.contains("aria-describedby"));
        }
        assert!(!html.contains("onclick"));
        assert!(!html.contains("onpointerdown"));
    }
    Ok(())
}

#[test]
fn popover_alert_dialog_drawer_and_sheet_keep_their_distinct_markup() -> Result<()> {
    let env = blade()?;
    let fixtures = oracle(include_str!("../../../fixtures/nunjucks/popover.json"))?;
    for case in &fixtures.cases {
        let shared = [
            r#"aria-controls="columns-pop-popover""#,
            r#"id="columns-pop-trigger""#,
            r#"data-side="bottom""#,
            r#"data-align="end""#,
            r#"<p>Toggle visible columns</p>"#,
        ];
        contains(&case.html, &shared);
        contains(&render_case(&env, &fixtures.component, case)?, &shared);
    }

    let html = env.render_str(
        concat!(
            r#"<x-bc-popover id="positioned" side="inline-end" align="start" trigger="ignored"><x-slot:trigger><b>Open</b></x-slot:trigger><p>Body</p></x-bc-popover>"#,
            r#"<x-bc-alert-dialog id="warning" title="ignored" description="Details" trigger="Warn"><x-slot:title><b>Warning</b></x-slot:title><x-slot:footer><button data-bc-dialog-close="true">Continue</button></x-slot:footer></x-bc-alert-dialog>"#,
            r#"<x-bc-drawer id="drawer" side="left" title="Drawer" :open="true"><p>Body</p><x-slot:footer><button data-bc-dialog-close="true">Done</button></x-slot:footer></x-bc-drawer>"#,
            r#"<x-bc-sheet id="sheet" title="Sheet" :close-on-overlay-click="false"><p>Body</p></x-bc-sheet>"#,
        ),
        Default::default(),
    )?;
    contains(
        &html,
        &[
            r#"data-side="inline-end" data-align="start"><p>Body</p>"#,
            "<b>Open</b></button>",
            r#"data-bc-dialog-open="warning""#,
            r#"<dialog id="warning" class="dialog" role="alertdialog" aria-labelledby="warning-title" aria-describedby="warning-description"><div>"#,
            r#"<h2 id="warning-title"><b>Warning</b></h2>"#,
            r#"<dialog id="drawer" class="drawer" data-side="left" aria-labelledby="drawer-title" open="open" data-bc-backdrop-close="true"><article>"#,
            r#"<footer><button data-bc-dialog-close="true">Done</button></footer></article>"#,
            r#"<dialog id="sheet" class="sheet" data-side="right" aria-labelledby="sheet-title" data-drawer-initialized="true"><article>"#,
            r#"aria-label="Close sheet" data-bc-dialog-close="true""#,
        ],
    );
    assert_eq!(html.matches("data-bc-backdrop-close").count(), 1);
    assert!(!html.contains("ignored"));
    assert!(!html.contains("onclick"));
    Ok(())
}

#[test]
fn plain_text_slots_and_structured_attributes_are_escaped() -> Result<()> {
    let env = register(Environment::builder(MemoryLoader::new()).plain_text(true))?.build();
    let payload = Value::string("<i>prop</i> &lt;");
    let html = env.render_str(
        concat!(
            r#"<x-bc-dialog id="escape" :description="payload" :footer="payload" trigger="ignore">"#,
            r#"<x-slot:trigger><b>Trigger</b></x-slot:trigger><x-slot:header><figure>Icon</figure></x-slot:header>"#,
            r#"<x-slot:title><i>Title</i></x-slot:title><p>Body</p></x-bc-dialog>"#,
            r#"<x-bc-combobox id="slot"><div role="option">Choice</div></x-bc-combobox>"#,
            r#"<x-bc-select.option :value="payload"><i>Option</i></x-bc-select.option>"#,
        ),
        ValueMap::from([("payload".into(), payload)]),
    )?;
    contains(
        &html,
        &[
            "&lt;b&gt;Trigger&lt;/b&gt;",
            "&lt;figure&gt;Icon&lt;/figure&gt;",
            "&lt;i&gt;Title&lt;/i&gt;",
            "&lt;p&gt;Body&lt;/p&gt;",
            "<footer>&lt;i&gt;prop&lt;/i&gt; &amp;lt;</footer>",
            "&lt;div role=&quot;option&quot;&gt;Choice&lt;/div&gt;",
            "&lt;i&gt;Option&lt;/i&gt;",
            r#"data-value="&lt;i&gt;prop&lt;/i&gt; &amp;lt;""#,
        ],
    );
    Ok(())
}

#[test]
fn validates_ids_choices_attribute_maps_and_tree_limits() -> Result<()> {
    let env = blade()?;
    for component in [
        "select",
        "combobox",
        "dialog",
        "alert-dialog",
        "popover",
        "drawer",
        "sheet",
    ] {
        for props in ["", r#"id="""#, r#"id="two words""#] {
            let template = format!("<x-bc-{component} {props} />");
            let result = env.render_str(&template, Default::default());
            assert!(
                matches!(result, Err(error) if error.kind == ErrorKind::Render),
                "{template}"
            );
        }
    }
    for template in [
        r#"<x-bc-popover id="ok" side="diagonal" />"#,
        r#"<x-bc-drawer id="ok" side="inline-end" />"#,
        r#"<x-bc-combobox id="ok" format="json" />"#,
        r#"<x-bc-select id="ok" :main-attrs="['ONCLICK' => 'bad']" />"#,
        r#"<x-bc-combobox id="ok" :input-attrs="['onfocus' => 'bad']" :clear="true" />"#,
        r#"<x-bc-popover id="ok" :popover-attrs="['href' => 'javascript:bad']" />"#,
        r#"<x-bc-popover id="ok" :trigger-attrs="['id' => 'another']" />"#,
        r#"<x-bc-dialog id="ok" :footer-attrs="['srcdoc' => 'bad']" />"#,
        r#"<x-bc-dialog id="ok" :dialog-attrs="['src' => '//host/path']" />"#,
        r#"<x-bc-select id="ok" :items="[['type' => 'item', 'attrs' => ['onmouseover' => 'bad']]]" />"#,
    ] {
        let result = env.render_str(template, Default::default());
        assert!(
            matches!(result, Err(error) if error.kind == ErrorKind::Render),
            "{template}"
        );
    }

    let mut nested = json!([{"value":"leaf"}]);
    for _ in 0..MAX_DEPTH {
        nested = json!([{"type":"group","items":nested}]);
    }
    let too_many = Json::Array(vec![json!({"type":"separator"}); MAX_ITEMS + 1]);
    for input in [&nested, &too_many] {
        let result = env.render_str(
            r#"<x-bc-select id="bounded" :items="items" />"#,
            ValueMap::from([("items".into(), Value::Json(input))]),
        );
        assert!(
            matches!(&result, Err(error) if error.kind == ErrorKind::Limit),
            "{result:?}"
        );
    }
    Ok(())
}
