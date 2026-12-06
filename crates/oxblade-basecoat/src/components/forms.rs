use oxblade::{
    error::Result,
    extend::{ComponentContext, Output},
    render::components::ComponentRegistration,
};

use super::{choice, close, open, with_default_slot};
use crate::html::{
    AttrDefault::{self, Bool, Omit, Text},
    validate_id, write_slot, write_slot_or_prop,
};

pub(super) const REGISTRATIONS: &[ComponentRegistration] = &[
    Label::OXBLADE_COMPONENT,
    Input::OXBLADE_COMPONENT,
    Textarea::OXBLADE_COMPONENT,
    Checkbox::OXBLADE_COMPONENT,
    Radio::OXBLADE_COMPONENT,
    RadioGroup::OXBLADE_COMPONENT,
    Switch::OXBLADE_COMPONENT,
    Slider::OXBLADE_COMPONENT,
    NativeSelect::OXBLADE_COMPONENT,
    InputGroup::OXBLADE_COMPONENT,
    InputOtp::OXBLADE_COMPONENT,
    Field::OXBLADE_COMPONENT,
];

fn aria_invalid(invalid: bool) -> AttrDefault<'static> {
    if invalid { Text("true") } else { Omit }
}

fn has_content(cx: &ComponentContext<'_, '_>, slot: &str, prop: Option<&str>) -> bool {
    prop.is_some_and(|text| !text.is_empty()) || !cx.slots().text(slot).is_empty()
}

#[derive(serde::Deserialize, oxblade::Shape)]
struct Label {
    #[serde(rename = "for")]
    target: Option<String>,
    for_id: Option<String>,
}

#[oxblade::component("basecoat::label")]
impl Label {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        let target = self
            .target
            .as_deref()
            .or(self.for_id.as_deref())
            .map(validate_id)
            .transpose()?;
        with_default_slot(
            out,
            cx,
            "label",
            &[("class", Text("label")), ("for", target.into())],
        )
    }
}

#[derive(serde::Deserialize, oxblade::Shape)]
struct Input {
    #[serde(default)]
    invalid: bool,
}

#[oxblade::component("basecoat::input")]
impl Input {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        input(out, cx, "text", Omit, self.invalid)
    }
}

fn input(
    out: &mut Output,
    cx: &ComponentContext<'_, '_>,
    kind: &str,
    role: AttrDefault<'_>,
    invalid: bool,
) -> Result<()> {
    open(
        out,
        cx,
        "input",
        &[
            ("type", Text(kind)),
            ("role", role),
            ("class", Text("input")),
            ("aria-invalid", aria_invalid(invalid)),
        ],
    )
}

#[derive(serde::Deserialize, oxblade::Shape)]
struct Textarea {
    #[serde(default)]
    invalid: bool,
    value: Option<String>,
}

#[oxblade::component("basecoat::textarea")]
impl Textarea {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        open(
            out,
            cx,
            "textarea",
            &[
                ("class", Text("textarea")),
                ("aria-invalid", aria_invalid(self.invalid)),
            ],
        )?;
        if let Some(value) = self.value.as_deref() {
            out.escaped(value)?;
        } else {
            write_slot(out, cx, "slot")?;
        }
        close(out, "textarea")
    }
}

enum ChoiceControl {
    Checkbox,
    Radio,
    Switch,
}

impl ChoiceControl {
    fn render(
        self,
        cx: &ComponentContext<'_, '_>,
        out: &mut Output,
        label: Option<&str>,
        invalid: bool,
    ) -> Result<()> {
        let (kind, role, wrapper) = match self {
            Self::Checkbox => ("checkbox", Omit, r#"<label class="label gap-3">"#),
            Self::Radio => ("radio", Omit, r#"<label class="flex items-center gap-3">"#),
            Self::Switch => (
                "checkbox",
                Text("switch"),
                r#"<label class="field" data-orientation="horizontal">"#,
            ),
        };
        let labeled = has_content(cx, "slot", label);
        if labeled {
            out.raw(wrapper)?;
        }
        input(out, cx, kind, role, invalid)?;
        if labeled {
            out.raw("<span>")?;
            write_slot_or_prop(out, cx, "slot", label)?;
            out.raw("</span></label>")?;
        }
        Ok(())
    }
}

#[derive(serde::Deserialize, oxblade::Shape)]
struct Checkbox {
    label: Option<String>,
    #[serde(default)]
    invalid: bool,
}

#[oxblade::component("basecoat::checkbox")]
impl Checkbox {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        ChoiceControl::Checkbox.render(cx, out, self.label.as_deref(), self.invalid)
    }
}

#[derive(serde::Deserialize, oxblade::Shape)]
struct Radio {
    label: Option<String>,
    #[serde(default)]
    invalid: bool,
}

#[oxblade::component("basecoat::radio")]
impl Radio {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        ChoiceControl::Radio.render(cx, out, self.label.as_deref(), self.invalid)
    }
}

#[derive(serde::Deserialize, oxblade::Shape)]
struct RadioGroup {
    label: Option<String>,
    legend: Option<String>,
    orientation: Option<String>,
}

#[oxblade::component("basecoat::radio-group")]
impl RadioGroup {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        let orientation = choice(
            self.orientation.as_deref(),
            &["horizontal", "vertical"],
            "invalid radio-group orientation",
        )?;
        open(
            out,
            cx,
            "fieldset",
            &[
                ("role", Text("radiogroup")),
                ("class", Text("grid gap-3")),
                ("data-slot", Text("radio-group")),
                ("aria-orientation", orientation.into()),
            ],
        )?;
        let legend = self.legend.as_deref().or(self.label.as_deref());
        if let Some(legend) = legend.filter(|legend| !legend.is_empty()) {
            out.raw("<legend>")?;
            out.escaped(legend)?;
            close(out, "legend")?;
        }
        write_slot(out, cx, "slot")?;
        close(out, "fieldset")
    }
}

#[derive(serde::Deserialize, oxblade::Shape)]
struct Switch {
    label: Option<String>,
    #[serde(default)]
    invalid: bool,
}

#[oxblade::component("basecoat::switch")]
impl Switch {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        ChoiceControl::Switch.render(cx, out, self.label.as_deref(), self.invalid)
    }
}

#[derive(serde::Deserialize, oxblade::Shape)]
struct Slider {
    #[serde(default)]
    invalid: bool,
}

#[oxblade::component("basecoat::slider")]
impl Slider {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        input(out, cx, "range", Omit, self.invalid)
    }
}

#[derive(serde::Deserialize, oxblade::Shape)]
struct NativeSelect {
    #[serde(default)]
    invalid: bool,
}

#[oxblade::component("basecoat::native-select")]
impl NativeSelect {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        with_default_slot(
            out,
            cx,
            "select",
            &[
                ("class", Text("select")),
                ("aria-invalid", aria_invalid(self.invalid)),
            ],
        )
    }
}

#[derive(serde::Deserialize, oxblade::Shape)]
struct InputGroup {
    orientation: Option<String>,
}

#[oxblade::component("basecoat::input-group")]
impl InputGroup {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        let orientation = choice(
            self.orientation.as_deref(),
            &["horizontal", "vertical"],
            "invalid input-group orientation",
        )?;
        open(
            out,
            cx,
            "div",
            &[
                ("class", Text("input-group")),
                ("data-orientation", orientation.into()),
            ],
        )?;
        addon(
            out,
            cx,
            "start",
            r#"<span role="group" data-align="inline-start">"#,
        )?;
        write_slot(out, cx, "slot")?;
        addon(out, cx, "end", r#"<span role="group" data-align="inline-end">"#)?;
        close(out, "div")
    }
}

fn addon(out: &mut Output, cx: &ComponentContext<'_, '_>, name: &str, opening: &str) -> Result<()> {
    if has_content(cx, name, None) {
        out.raw(opening)?;
        write_slot(out, cx, name)?;
        close(out, "span")?;
    }
    Ok(())
}

const OTP_SEPARATOR: &str = r#"<svg aria-hidden="true" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M5 12h14"/></svg>"#;

#[derive(serde::Deserialize, oxblade::Shape)]
struct InputOtp {
    id: String,
    length: Option<usize>,
    name: Option<String>,
    separator_after: Option<usize>,
    #[serde(default)]
    invalid: bool,
}

#[oxblade::component("basecoat::input-otp")]
impl InputOtp {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        let id = validate_id(&self.id)?;
        let length = self.length.unwrap_or(6).clamp(1, 16);
        let name = self.name.as_deref().unwrap_or("code");
        open(out, cx, "div", &[("class", Text("input-otp")), ("id", Text(id))])?;
        out.raw(r#"<input class="input" type="text" name=""#)?;
        out.escaped(name)?;
        out.raw(r#"" aria-label="Verification code" inputmode="numeric" autocomplete="one-time-code" spellcheck="false" maxlength=""#)?;
        out.raw(&length.to_string())?;
        out.raw(r#"" value="" dir="ltr""#)?;
        if self.invalid {
            out.raw(r#" aria-invalid="true""#)?;
        }
        out.raw(r#"><div aria-hidden="true"><div>"#)?;
        for index in 0..length {
            if index != 0 && Some(index) == self.separator_after {
                out.raw("</div>")?;
                out.raw(OTP_SEPARATOR)?;
                out.raw("<div>")?;
            }
            out.raw("<span></span>")?;
        }
        out.raw("</div></div></div>")
    }
}

#[derive(serde::Deserialize, oxblade::Shape)]
struct Field {
    id: Option<String>,
    label: Option<String>,
    description: Option<String>,
    error: Option<String>,
    #[serde(default)]
    required: bool,
    #[serde(default)]
    invalid: bool,
    orientation: Option<String>,
}

#[oxblade::component("basecoat::field")]
impl Field {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        let id = self.id.as_deref().map(validate_id).transpose()?;
        let orientation = choice(
            self.orientation.as_deref(),
            &["vertical", "horizontal", "responsive"],
            "invalid field orientation",
        )?;
        let description = has_content(cx, "description", self.description.as_deref());
        let error = has_content(cx, "error", self.error.as_deref());
        let label = has_content(cx, "label", self.label.as_deref());
        let description_id = id.filter(|_| description).map(|id| format!("{id}-description"));
        let error_id = id.filter(|_| error).map(|id| format!("{id}-error"));
        let described_by = [description_id.as_deref(), error_id.as_deref()]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(" ");
        // Slots are already rendered. The group references the messages without rewriting the
        // caller's control markup. The caller can also set aria-describedby on the control.
        open(
            out,
            cx,
            "div",
            &[
                ("role", Text("group")),
                ("class", Text("field")),
                ("data-orientation", orientation.into()),
                ("data-invalid", Bool(self.invalid || error)),
                ("data-required", Bool(self.required)),
                (
                    "aria-describedby",
                    (!described_by.is_empty()).then_some(described_by.as_str()).into(),
                ),
            ],
        )?;
        let section =
            matches!(orientation, Some("horizontal" | "responsive")) && label && (description || error);
        if section {
            out.raw("<section>")?;
        }
        if label {
            out.raw("<label")?;
            identifier_attribute(out, "for", id)?;
            out.raw(">")?;
            write_slot_or_prop(out, cx, "label", self.label.as_deref())?;
            if self.required {
                out.raw(r#" <span aria-hidden="true">*</span>"#)?;
            }
            close(out, "label")?;
        }
        if !section {
            write_slot(out, cx, "slot")?;
        }
        if description {
            out.raw("<p")?;
            identifier_attribute(out, "id", description_id.as_deref())?;
            out.raw(">")?;
            write_slot_or_prop(out, cx, "description", self.description.as_deref())?;
            close(out, "p")?;
        }
        if error {
            out.raw(r#"<p role="alert""#)?;
            identifier_attribute(out, "id", error_id.as_deref())?;
            out.raw(">")?;
            write_slot_or_prop(out, cx, "error", self.error.as_deref())?;
            close(out, "p")?;
        }
        if section {
            close(out, "section")?;
            write_slot(out, cx, "slot")?;
        }
        close(out, "div")
    }
}

fn identifier_attribute(out: &mut Output, attr: &'static str, id: Option<&str>) -> Result<()> {
    if let Some(id) = id {
        let id = validate_id(id)?;
        out.raw(" ")?;
        out.raw(attr)?;
        out.raw("=\"")?;
        out.escaped(id)?;
        out.raw("\"")?;
    }
    Ok(())
}
