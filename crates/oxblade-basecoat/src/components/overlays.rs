use oxblade::{
    error::Result,
    extend::{ComponentContext, Output},
    render::components::ComponentRegistration,
};

use super::{choice, with_default_slot};
use crate::{Error, html::AttrDefault::Text};

pub(super) const REGISTRATIONS: &[ComponentRegistration] = &[Tooltip::OXBLADE_COMPONENT];

#[derive(serde::Deserialize, oxblade::Shape)]
struct Tooltip {
    text: String,
    side: Option<String>,
    align: Option<String>,
    tag: Option<String>,
}

#[oxblade::component("basecoat::tooltip")]
impl Tooltip {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        if self.text.trim().is_empty() {
            return Err(Error::InvalidConfig("tooltip text must not be empty").into());
        }
        let side = choice(
            self.side.as_deref(),
            &["top", "bottom", "left", "right", "inline-start", "inline-end"],
            "invalid tooltip side",
        )?;
        let align = choice(
            self.align.as_deref(),
            &["start", "center", "end"],
            "invalid tooltip alignment",
        )?;
        let tag = choice(
            self.tag.as_deref(),
            &["span", "div", "a", "button"],
            "invalid tooltip trigger tag",
        )?
        .unwrap_or("span");

        with_default_slot(
            out,
            cx,
            tag,
            &[
                ("type", (tag == "button").then_some("button").into()),
                ("data-tooltip", Text(&self.text)),
                ("data-side", side.into()),
                ("data-align", align.into()),
            ],
        )
    }
}
