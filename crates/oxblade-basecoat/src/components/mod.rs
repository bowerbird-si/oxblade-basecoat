mod actions;
mod assets;
mod data;
mod feedback;
mod forms;
mod layout;
mod macros_forms_overlays;
mod macros_nav_feedback;
mod navigation;
mod overlays;

use oxblade::{
    error::Result,
    extend::{ComponentContext, Output},
    render::components::ComponentRegistration,
};

use crate::{
    Error,
    html::{AttrDefault, merge_attributes, write_slot},
};

pub(super) use assets::directives as asset_directives;

pub(super) fn registrations() -> Vec<ComponentRegistration> {
    [
        actions::REGISTRATIONS,
        feedback::REGISTRATIONS,
        forms::REGISTRATIONS,
        layout::REGISTRATIONS,
        macros_forms_overlays::REGISTRATIONS,
        macros_nav_feedback::REGISTRATIONS,
        navigation::REGISTRATIONS,
        overlays::REGISTRATIONS,
        data::REGISTRATIONS,
        assets::REGISTRATIONS,
    ]
    .concat()
}

fn open(
    out: &mut Output,
    cx: &ComponentContext<'_, '_>,
    tag: &str,
    defaults: &[(&str, AttrDefault<'_>)],
) -> Result<()> {
    let attributes = merge_attributes(cx.attributes(), defaults)?;
    out.raw("<")?;
    out.raw(tag)?;
    if !attributes.is_empty() {
        out.raw(" ")?;
        out.raw(&attributes)?;
    }
    out.raw(">")
}

fn close(out: &mut Output, tag: &str) -> Result<()> {
    out.raw("</")?;
    out.raw(tag)?;
    out.raw(">")
}

fn with_default_slot(
    out: &mut Output,
    cx: &ComponentContext<'_, '_>,
    tag: &str,
    defaults: &[(&str, AttrDefault<'_>)],
) -> Result<()> {
    open(out, cx, tag, defaults)?;
    write_slot(out, cx, "slot")?;
    close(out, tag)
}

fn choice<'a>(value: Option<&'a str>, allowed: &[&str], message: &'static str) -> Result<Option<&'a str>> {
    match value {
        Some(value) if !allowed.contains(&value) => Err(Error::InvalidConfig(message).into()),
        _ => Ok(value),
    }
}
