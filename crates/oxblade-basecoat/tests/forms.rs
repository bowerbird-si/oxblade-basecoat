//! Render native Forms components through the public registration and Blade slots.

use oxblade::{
    engine::Environment,
    error::{ErrorKind, Result},
    loader::MemoryLoader,
    value::{Value, ValueMap},
};
use oxblade_basecoat::register;

fn blade() -> Result<Environment<MemoryLoader>> {
    Ok(register(Environment::builder(MemoryLoader::new()))?.build())
}

fn contains(html: &str, expected: &[&str]) {
    for expected in expected {
        assert!(html.contains(expected), "missing {expected} in {html}");
    }
}

#[test]
fn label_input_textarea_and_select_pass_through_native_attributes() -> Result<()> {
    let html = blade()?.render_str(
        concat!(
            r#"<x-basecoat::label for="email" class="custom"><em>Email</em></x-basecoat::label>"#,
            r#"<x-bc-label for-id="message">Message</x-bc-label>"#,
            r#"<x-bc-input />"#,
            r#"<x-bc-input type="email" id="email" placeholder="Email" value="me@example.test" name="email" class="custom" v-model="email" wire:model="email" :invalid="true" :required="true" />"#,
            r#"<x-bc-textarea id="message" rows="3" :invalid="true">Write here</x-bc-textarea>"#,
            r#"<x-bc-native-select name="fruit" :invalid="true"><optgroup label="Fruit"><option value="apple">Apple</option></optgroup></x-bc-native-select>"#,
        ),
        Default::default(),
    )?;
    contains(
        &html,
        &[
            r#"<label class="label custom" for="email"><em>Email</em></label>"#,
            r#"<label class="label" for="message">Message</label>"#,
            r#"<input type="text" class="input">"#,
            r#"<input type="email" class="input custom" aria-invalid="true""#,
            r#"id="email""#,
            r#"placeholder="Email""#,
            r#"value="me@example.test""#,
            r#"name="email""#,
            r#"v-model="email""#,
            r#"wire:model="email""#,
            r#"required="required""#,
            r#"<textarea class="textarea" aria-invalid="true" id="message" rows="3">Write here</textarea>"#,
            r#"<select class="select" aria-invalid="true" name="fruit"><optgroup label="Fruit"><option value="apple">Apple</option></optgroup></select>"#,
        ],
    );
    Ok(())
}

#[test]
fn choice_controls_and_range_use_native_controls() -> Result<()> {
    let html = blade()?.render_str(
        concat!(
            r#"<x-bc-checkbox />"#,
            r#"<x-bc-checkbox name="terms" label="Terms" :checked="true" :invalid="true" />"#,
            r#"<x-bc-radio-group legend="Plan" orientation="vertical"><x-bc-radio name="plan" value="basic"><b>Basic</b></x-bc-radio><x-bc-radio name="plan" value="plus" /></x-bc-radio-group>"#,
            r#"<x-bc-radio-group label="Color" />"#,
            r#"<x-bc-switch aria-label="Mute" />"#,
            r#"<x-bc-switch label="Ignored" disabled="disabled" data-size="sm">Airplane Mode</x-bc-switch>"#,
            r#"<x-bc-slider class="w-full" min="0" max="100" step="5" value="25" />"#,
        ),
        Default::default(),
    )?;
    contains(
        &html,
        &[
            r#"<input type="checkbox" class="input">"#,
            r#"<label class="label gap-3"><input type="checkbox" class="input" aria-invalid="true" name="terms" checked="checked"><span>Terms</span></label>"#,
            r#"<fieldset role="radiogroup" class="grid gap-3" data-slot="radio-group" aria-orientation="vertical"><legend>Plan</legend>"#,
            r#"<label class="flex items-center gap-3"><input type="radio" class="input" name="plan" value="basic"><span><b>Basic</b></span></label><input type="radio" class="input" name="plan" value="plus"></fieldset>"#,
            r#"data-slot="radio-group"><legend>Color</legend></fieldset>"#,
            r#"<input type="checkbox" role="switch" class="input" aria-label="Mute">"#,
            r#"<label class="field" data-orientation="horizontal"><input type="checkbox" role="switch" class="input" disabled="disabled" data-size="sm"><span>Airplane Mode</span></label>"#,
            r#"<input type="range" class="input w-full" min="0" max="100" step="5" value="25">"#,
        ],
    );
    assert!(!html.contains("Ignored"));
    Ok(())
}

#[test]
fn input_group_keeps_slot_order_and_omits_empty_addons() -> Result<()> {
    let html = blade()?.render_str(
        concat!(
            r#"<x-bc-input-group class="search"><x-slot:start><svg></svg></x-slot:start><x-bc-input type="search" /><x-slot:end><kbd>⌘ K</kbd></x-slot:end></x-bc-input-group>"#,
            r#"<x-bc-input-group><x-slot:start></x-slot:start><input></x-bc-input-group>"#,
        ),
        Default::default(),
    )?;
    assert_eq!(
        html,
        concat!(
            r#"<div class="input-group search"><span role="group" data-align="inline-start"><svg></svg></span><input type="search" class="input"><span role="group" data-align="inline-end"><kbd>⌘ K</kbd></span></div>"#,
            r#"<div class="input-group"><input></div>"#,
        ),
    );
    Ok(())
}

#[test]
fn otp_renders_one_accessible_control_and_bounded_visual_slots() -> Result<()> {
    let env = blade()?;
    let html = env.render_str(
        r#"<x-bc-input-otp id="verify" class="custom" name="verification" :separator-after="3" :invalid="true" />"#,
        Default::default(),
    )?;
    contains(
        &html,
        &[
            r#"<div class="input-otp custom" id="verify"><input class="input" type="text" name="verification""#,
            r#"aria-label="Verification code" inputmode="numeric" autocomplete="one-time-code" spellcheck="false" maxlength="6" value="" dir="ltr" aria-invalid="true""#,
            r#"<div aria-hidden="true"><div><span></span><span></span><span></span></div><svg aria-hidden="true""#,
            r#"</svg><div><span></span><span></span><span></span></div></div></div>"#,
        ],
    );
    assert_eq!(html.matches("<input ").count(), 1);
    assert_eq!(html.matches("<span></span>").count(), 6);

    let html = env.render_str(
        r#"<x-bc-input-otp id="verify" :length="50" :separator-after="16" />"#,
        Default::default(),
    )?;
    contains(&html, &[r#"name="code""#, r#"maxlength="16""#]);
    assert_eq!(html.matches("<span></span>").count(), 16);
    assert!(!html.contains("<svg"));
    assert!(!html.contains("aria-invalid"));

    let html = env.render_str(
        r#"<x-bc-input-otp id="verify" :length="0" />"#,
        Default::default(),
    )?;
    contains(&html, &[r#"maxlength="1""#]);
    assert_eq!(html.matches("<span></span>").count(), 1);
    Ok(())
}

#[test]
fn field_wires_label_help_and_error_and_preserves_control_slot() -> Result<()> {
    let html = blade()?.render_str(
        concat!(
            r#"<x-bc-field id="email" label="Ignored" description="Ignored" error="Ignored" :required="true" :invalid="true"><x-slot:label><strong>Email</strong></x-slot:label><x-slot:description><em>Work email</em></x-slot:description><x-slot:error>Try again</x-slot:error><x-bc-input id="email" type="email" aria-describedby="email-description email-error" :invalid="true" :required="true" /></x-bc-field>"#,
            r#"<x-bc-field orientation="responsive" id="name" label="Name" description="Full name"><x-bc-input id="name" /></x-bc-field>"#,
            r#"<x-bc-field label="Note" error="Missing"><textarea></textarea></x-bc-field>"#,
        ),
        Default::default(),
    )?;
    contains(
        &html,
        &[
            r#"<div role="group" class="field" data-invalid="data-invalid" data-required="data-required" aria-describedby="email-description email-error">"#,
            r#"<label for="email"><strong>Email</strong> <span aria-hidden="true">*</span></label>"#,
            r#"<input type="email" class="input" aria-invalid="true" id="email" aria-describedby="email-description email-error" required="required">"#,
            r#"<p id="email-description"><em>Work email</em></p><p role="alert" id="email-error">Try again</p>"#,
            r#"<div role="group" class="field" data-orientation="responsive" aria-describedby="name-description"><section><label for="name">Name</label><p id="name-description">Full name</p></section><input type="text" class="input" id="name"></div>"#,
            r#"<label>Note</label><textarea></textarea><p role="alert">Missing</p>"#,
        ],
    );
    assert!(!html.contains("Ignored"));
    Ok(())
}

#[test]
fn prop_text_is_escaped_and_textarea_value_takes_precedence() -> Result<()> {
    let mut data = ValueMap::new();
    data.insert("payload".into(), Value::string(r#"&lt; "</textarea><img src=x>"#));
    let html = blade()?.render_str(
        concat!(
            r#"<x-bc-textarea :value="payload">Ignored</x-bc-textarea>"#,
            r#"<x-bc-textarea value="">Ignored</x-bc-textarea>"#,
            r#"<x-bc-checkbox :label="payload" />"#,
            r#"<x-bc-radio-group :legend="payload" />"#,
            r#"<x-bc-input-otp id="verify" :name="payload" />"#,
            r#"<x-bc-field :label="payload" :description="payload" :error="payload" />"#,
        ),
        data,
    )?;
    let escaped = r#"&amp;lt; &quot;&lt;/textarea&gt;&lt;img src=x&gt;"#;
    contains(
        &html,
        &[
            &format!(r#"<textarea class="textarea">{escaped}</textarea>"#),
            r#"<textarea class="textarea"></textarea>"#,
            &format!("<span>{escaped}</span></label>"),
            &format!("<legend>{escaped}</legend>"),
            &format!(r#"name="{escaped}""#),
            &format!("<label>{escaped}</label><p>{escaped}</p>"),
            &format!(r#"<p role="alert">{escaped}</p>"#),
        ],
    );
    assert!(!html.contains("Ignored"));
    assert!(!html.contains("<img"));
    Ok(())
}

#[test]
fn plain_text_slots_are_escaped_and_invalid_inputs_are_rejected() -> Result<()> {
    let env = register(Environment::builder(MemoryLoader::new()).plain_text(true))?.build();
    let html = env.render_str(
        r#"<x-bc-field label="Fallback"><x-slot:label><b>Label</b></x-slot:label><i>Body</i></x-bc-field>"#,
        Default::default(),
    )?;
    contains(
        &html,
        &["<label>&lt;b&gt;Label&lt;/b&gt;</label>&lt;i&gt;Body&lt;/i&gt;"],
    );
    let env = blade()?;
    for template in [
        r#"<x-bc-input-otp />"#,
        r#"<x-bc-input-otp id="" />"#,
        r#"<x-bc-input-otp id="bad id" />"#,
        r#"<x-bc-label for-id="bad id" />"#,
        r#"<x-bc-field id="bad id" />"#,
        r#"<x-bc-field orientation="diagonal" />"#,
        r#"<x-bc-radio-group orientation="diagonal" />"#,
        r#"<x-bc-input action="javascript:run" />"#,
    ] {
        let result = env.render_str(template, Default::default());
        assert!(
            matches!(&result, Err(error) if error.kind == ErrorKind::Render),
            "{template}: {result:?}",
        );
    }
    Ok(())
}
