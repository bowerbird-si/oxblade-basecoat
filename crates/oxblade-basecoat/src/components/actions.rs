use oxblade::{
    error::Result,
    extend::{ComponentContext, Output},
    render::components::ComponentRegistration,
};

use super::{choice, close, open, with_default_slot};
use crate::{
    html::{AttrDefault, AttrDefault::Text, write_slot},
    icons,
};

pub(super) const REGISTRATIONS: &[ComponentRegistration] = &[
    Button::OXBLADE_COMPONENT,
    ButtonGroup::OXBLADE_COMPONENT,
    Toggle::OXBLADE_COMPONENT,
    ToggleGroup::OXBLADE_COMPONENT,
    ThemeSwitcher::OXBLADE_COMPONENT,
];

fn size(value: Option<&str>) -> Result<AttrDefault<'_>> {
    Ok(choice(
        value,
        &[
            "xs", "sm", "default", "lg", "icon", "icon-xs", "icon-sm", "icon-lg", "sm-icon", "lg-icon",
        ],
        "invalid button size",
    )?
    .map(|value| match value {
        "sm-icon" => "icon-sm",
        "lg-icon" => "icon-lg",
        other => other,
    })
    .into())
}

fn orientation(value: Option<&str>) -> Result<AttrDefault<'_>> {
    Ok(
        choice(value, &["horizontal", "vertical"], "invalid group orientation")?
            .filter(|value| *value == "vertical")
            .into(),
    )
}

fn toggle_variant(value: Option<&str>) -> Result<Option<&str>> {
    choice(value, &["ghost", "outline"], "invalid toggle variant")
}

#[derive(serde::Deserialize, oxblade::Shape)]
struct Button {
    variant: Option<String>,
    size: Option<String>,
    href: Option<String>,
}

#[oxblade::component("basecoat::button")]
impl Button {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        let variant = choice(
            self.variant.as_deref(),
            &["primary", "secondary", "outline", "ghost", "link", "destructive"],
            "invalid button variant",
        )?;
        let (tag, mode) = match &self.href {
            Some(href) => ("a", ("href", Text(href))),
            None => ("button", ("type", Text("button"))),
        };
        open(
            out,
            cx,
            tag,
            &[
                mode,
                ("class", Text("btn")),
                ("data-variant", variant.into()),
                ("data-size", size(self.size.as_deref())?),
            ],
        )?;
        write_slot(out, cx, "icon")?;
        write_slot(out, cx, "slot")?;
        close(out, tag)
    }
}

#[derive(serde::Deserialize, oxblade::Shape)]
struct ButtonGroup {
    orientation: Option<String>,
}

#[oxblade::component("basecoat::button-group")]
impl ButtonGroup {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        with_default_slot(
            out,
            cx,
            "div",
            &[
                ("role", Text("group")),
                ("class", Text("button-group")),
                ("data-orientation", orientation(self.orientation.as_deref())?),
            ],
        )
    }
}

#[derive(serde::Deserialize, oxblade::Shape)]
struct Toggle {
    #[serde(default)]
    pressed: bool,
    variant: Option<String>,
    size: Option<String>,
}

#[oxblade::component("basecoat::toggle")]
impl Toggle {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        let variant = toggle_variant(self.variant.as_deref())?.unwrap_or("ghost");
        open(
            out,
            cx,
            "button",
            &[
                ("type", Text("button")),
                ("class", Text("btn")),
                ("data-variant", Text(variant)),
                ("data-size", size(self.size.as_deref())?),
                ("aria-pressed", AttrDefault::Bool(self.pressed)),
            ],
        )?;
        write_slot(out, cx, "icon")?;
        write_slot(out, cx, "slot")?;
        close(out, "button")
    }
}

#[derive(serde::Deserialize, oxblade::Shape)]
struct ToggleGroup {
    variant: Option<String>,
    size: Option<String>,
    orientation: Option<String>,
}

#[oxblade::component("basecoat::toggle-group")]
impl ToggleGroup {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        with_default_slot(
            out,
            cx,
            "fieldset",
            &[
                ("class", Text("button-group")),
                ("role", Text("group")),
                ("data-variant", toggle_variant(self.variant.as_deref())?.into()),
                ("data-size", size(self.size.as_deref())?),
                ("data-orientation", orientation(self.orientation.as_deref())?),
            ],
        )
    }
}

#[derive(serde::Deserialize, oxblade::Shape)]
struct ThemeSwitcher {
    label: Option<String>,
    side: Option<String>,
}

#[oxblade::component("basecoat::theme-switcher")]
impl ThemeSwitcher {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        let label = self.label.as_deref().unwrap_or("Toggle dark mode");
        let side = choice(
            self.side.as_deref(),
            &["top", "right", "bottom", "left"],
            "invalid tooltip side",
        )?
        .unwrap_or("bottom");
        open(
            out,
            cx,
            "button",
            &[
                ("type", Text("button")),
                ("class", Text("btn size-8")),
                ("data-variant", Text("outline")),
                ("data-size", Text("icon")),
                ("aria-label", Text(label)),
                ("data-tooltip", Text(label)),
                ("data-side", Text(side)),
                ("data-bc-theme-toggle", AttrDefault::Bool(true)),
            ],
        )?;
        out.raw("<span class=\"hidden dark:block\">")?;
        if !write_slot(out, cx, "light")? {
            out.raw(icons::SUN)?;
        }
        out.raw("</span><span class=\"block dark:hidden\">")?;
        if !write_slot(out, cx, "dark")? {
            out.raw(icons::MOON)?;
        }
        out.raw("</span></button>")
    }
}
