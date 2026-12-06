use oxblade::{
    error::Result,
    extend::{ComponentContext, Output},
    render::components::ComponentRegistration,
};

use super::{choice, close, open, with_default_slot};
use crate::{
    Error,
    html::{AttrDefault::Text, write_slot, write_slot_or_prop},
    icons,
};

pub(super) const REGISTRATIONS: &[ComponentRegistration] = &[
    Alert::OXBLADE_COMPONENT,
    Badge::OXBLADE_COMPONENT,
    Progress::OXBLADE_COMPONENT,
    skeleton::Skeleton::OXBLADE_COMPONENT,
    Spinner::OXBLADE_COMPONENT,
    Empty::OXBLADE_COMPONENT,
    Marker::OXBLADE_COMPONENT,
];

fn has_content(cx: &ComponentContext<'_, '_>, slot: &str, prop: Option<&str>) -> bool {
    prop.is_some_and(|text| !text.is_empty()) || !cx.slots().text(slot).is_empty()
}

fn wrapped(
    out: &mut Output,
    cx: &ComponentContext<'_, '_>,
    tag: &str,
    slot: &str,
    prop: Option<&str>,
) -> Result<()> {
    if has_content(cx, slot, prop) {
        out.raw("<")?;
        out.raw(tag)?;
        out.raw(">")?;
        write_slot_or_prop(out, cx, slot, prop)?;
        close(out, tag)?;
    }
    Ok(())
}

#[derive(serde::Deserialize, oxblade::Shape)]
struct Alert {
    variant: Option<String>,
    title: Option<String>,
    description: Option<String>,
}

#[oxblade::component("basecoat::alert")]
impl Alert {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        let variant = choice(
            self.variant.as_deref(),
            &["default", "destructive"],
            "invalid alert variant",
        )?;
        let destructive = variant == Some("destructive");
        open(
            out,
            cx,
            "div",
            &[
                ("class", Text("alert")),
                ("role", Text(if destructive { "alert" } else { "status" })),
                ("data-variant", variant.filter(|_| destructive).into()),
            ],
        )?;
        write_slot(out, cx, "icon")?;
        wrapped(out, cx, "h2", "title", self.title.as_deref())?;
        let description = self.description.as_deref();
        if has_content(cx, "slot", description) || has_content(cx, "description", None) {
            out.raw("<section>")?;
            if !write_slot(out, cx, "slot")? {
                write_slot_or_prop(out, cx, "description", description)?;
            }
            out.raw("</section>")?;
        }
        wrapped(out, cx, "footer", "actions", None)?;
        close(out, "div")
    }
}

#[derive(serde::Deserialize, oxblade::Shape)]
struct Badge {
    variant: Option<String>,
    href: Option<String>,
}

#[oxblade::component("basecoat::badge")]
impl Badge {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        let variant = choice(
            self.variant.as_deref(),
            &["primary", "secondary", "outline", "destructive"],
            "invalid badge variant",
        )?;
        let tag = if self.href.is_some() { "a" } else { "span" };
        open(
            out,
            cx,
            tag,
            &[
                ("class", Text("badge")),
                ("href", self.href.as_deref().into()),
                ("data-variant", variant.into()),
            ],
        )?;
        write_slot(out, cx, "icon")?;
        write_slot(out, cx, "slot")?;
        close(out, tag)
    }
}

#[derive(serde::Deserialize, oxblade::Shape)]
struct Progress {
    #[serde(default)]
    value: f64,
    min: Option<f64>,
    max: Option<f64>,
    label: Option<String>,
}

#[oxblade::component("basecoat::progress")]
impl Progress {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        let min = self.min.unwrap_or(0.0);
        let max = self.max.unwrap_or(100.0);
        let range = max - min;
        if !self.value.is_finite() || !range.is_finite() || range <= 0.0 {
            return Err(Error::InvalidConfig("progress requires finite values and min < max").into());
        }
        let value = self.value.clamp(min, max);
        let percent = (value - min) / range * 100.0;
        open(
            out,
            cx,
            "div",
            &[
                ("class", Text("progress")),
                ("role", Text("progressbar")),
                ("aria-label", self.label.as_deref().into()),
                ("aria-valuenow", Text(&value.to_string())),
                ("aria-valuemin", Text(&min.to_string())),
                ("aria-valuemax", Text(&max.to_string())),
            ],
        )?;
        out.raw(&format!("<span style=\"width: {percent}%\"></span>"))?;
        close(out, "div")
    }
}

// oxblade 0.3.4 generates an unused mutable binding for a prop-free component.
#[allow(unused_mut)]
mod skeleton {
    use super::*;

    #[derive(serde::Deserialize, oxblade::Shape)]
    pub(super) struct Skeleton {}

    #[oxblade::component("basecoat::skeleton")]
    impl Skeleton {
        fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
            with_default_slot(
                out,
                cx,
                "div",
                &[("class", Text("skeleton")), ("aria-hidden", Text("true"))],
            )
        }
    }
}

#[derive(serde::Deserialize, oxblade::Shape)]
struct Spinner {
    label: Option<String>,
}

#[oxblade::component("basecoat::spinner")]
impl Spinner {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        open(
            out,
            cx,
            "svg",
            &[
                ("role", Text("status")),
                ("aria-label", Text(self.label.as_deref().unwrap_or("Loading"))),
                ("class", Text("animate-spin")),
                ("xmlns", Text("http://www.w3.org/2000/svg")),
                ("width", Text("24")),
                ("height", Text("24")),
                ("viewBox", Text("0 0 24 24")),
                ("fill", Text("none")),
                ("stroke", Text("currentColor")),
                ("stroke-width", Text("2")),
                ("stroke-linecap", Text("round")),
                ("stroke-linejoin", Text("round")),
            ],
        )?;
        out.raw(icons::SPINNER_PATH)?;
        write_slot(out, cx, "slot")?;
        close(out, "svg")
    }
}

#[derive(serde::Deserialize, oxblade::Shape)]
struct Empty {
    title: Option<String>,
    description: Option<String>,
}

#[oxblade::component("basecoat::empty")]
impl Empty {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        open(out, cx, "section", &[("class", Text("empty"))])?;
        out.raw("<header>")?;
        if has_content(cx, "media", None) {
            wrapped(out, cx, "figure", "media", None)?;
        } else {
            wrapped(out, cx, "figure", "icon", None)?;
        }
        wrapped(out, cx, "h3", "title", self.title.as_deref())?;
        wrapped(out, cx, "p", "description", self.description.as_deref())?;
        out.raw("</header>")?;
        if ["slot", "body", "actions"]
            .iter()
            .any(|slot| has_content(cx, slot, None))
        {
            out.raw("<section>")?;
            if !write_slot(out, cx, "body")? {
                write_slot(out, cx, "slot")?;
            }
            write_slot(out, cx, "actions")?;
            out.raw("</section>")?;
        }
        close(out, "section")
    }
}

#[derive(serde::Deserialize, oxblade::Shape)]
struct Marker {
    label: Option<String>,
    variant: Option<String>,
}

#[oxblade::component("basecoat::marker")]
impl Marker {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        let variant = choice(
            self.variant.as_deref(),
            &["default", "separator", "border"],
            "invalid marker variant",
        )?;
        open(
            out,
            cx,
            "div",
            &[
                ("class", Text("marker")),
                ("role", Text("status")),
                ("data-variant", variant.filter(|value| *value != "default").into()),
            ],
        )?;
        write_slot(out, cx, "icon")?;
        wrapped(out, cx, "span", "slot", self.label.as_deref())?;
        close(out, "div")
    }
}
