use oxblade::{
    error::Result,
    extend::{ComponentContext, Output},
    render::components::ComponentRegistration,
};

use super::{choice, close, open, with_default_slot};
use crate::{
    Error,
    html::{
        AttrDefault::{Bool, Text},
        write_slot, write_slot_or_prop,
    },
    icons,
};

pub(super) const REGISTRATIONS: &[ComponentRegistration] = &[
    Card::OXBLADE_COMPONENT,
    CardHeader::OXBLADE_COMPONENT,
    card_sections::CardContent::OXBLADE_COMPONENT,
    card_sections::CardFooter::OXBLADE_COMPONENT,
    Accordion::OXBLADE_COMPONENT,
    AccordionItem::OXBLADE_COMPONENT,
    Collapsible::OXBLADE_COMPONENT,
    Separator::OXBLADE_COMPONENT,
    ScrollArea::OXBLADE_COMPONENT,
    AspectRatio::OXBLADE_COMPONENT,
    Direction::OXBLADE_COMPONENT,
    Item::OXBLADE_COMPONENT,
];

fn has_slot(cx: &ComponentContext<'_, '_>, name: &str) -> bool {
    !cx.slots().text(name).is_empty()
}

fn wrapped(
    out: &mut Output,
    cx: &ComponentContext<'_, '_>,
    tag: &str,
    slot: &str,
    prop: Option<&str>,
) -> Result<()> {
    if has_slot(cx, slot) || prop.is_some_and(|text| !text.is_empty()) {
        out.raw("<")?;
        out.raw(tag)?;
        out.raw(">")?;
        write_slot_or_prop(out, cx, slot, prop)?;
        close(out, tag)?;
    }
    Ok(())
}

#[derive(serde::Deserialize, oxblade::Shape)]
struct Card {
    title: Option<String>,
    description: Option<String>,
    #[serde(default)]
    raw: bool,
}

#[oxblade::component("basecoat::card")]
impl Card {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        let title = self.title.as_deref();
        let description = self.description.as_deref();
        let header = [title, description]
            .into_iter()
            .flatten()
            .any(|text| !text.is_empty())
            || ["header", "title", "description", "action"]
                .into_iter()
                .any(|slot| has_slot(cx, slot));
        let footer = has_slot(cx, "footer");

        open(out, cx, "div", &[("class", Text("card"))])?;
        if header {
            out.raw("<header>")?;
            render_card_header(out, cx, "header", title, description)?;
            out.raw("</header>")?;
        }
        if !self.raw && (header || footer) {
            wrapped(out, cx, "section", "slot", None)?;
        } else {
            write_slot(out, cx, "slot")?;
        }
        wrapped(out, cx, "footer", "footer", None)?;
        close(out, "div")
    }
}

fn render_card_header(
    out: &mut Output,
    cx: &ComponentContext<'_, '_>,
    body: &str,
    title: Option<&str>,
    description: Option<&str>,
) -> Result<()> {
    if has_slot(cx, body) {
        write_slot(out, cx, body)?;
    } else {
        wrapped(out, cx, "h2", "title", title)?;
        wrapped(out, cx, "p", "description", description)?;
    }
    if has_slot(cx, "action") {
        out.raw(r#"<div class="card-action">"#)?;
        write_slot(out, cx, "action")?;
        out.raw("</div>")?;
    }
    Ok(())
}

#[derive(serde::Deserialize, oxblade::Shape)]
struct CardHeader {
    title: Option<String>,
    description: Option<String>,
}

#[oxblade::component("basecoat::card.header")]
impl CardHeader {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        open(out, cx, "header", &[])?;
        render_card_header(
            out,
            cx,
            "slot",
            self.title.as_deref(),
            self.description.as_deref(),
        )?;
        close(out, "header")
    }
}

// oxblade 0.3.4 generates an unused mutable binding for a prop-free component.
#[allow(unused_mut)]
mod card_sections {
    use super::*;

    #[derive(serde::Deserialize, oxblade::Shape)]
    pub(super) struct CardContent {}

    #[oxblade::component("basecoat::card.content")]
    impl CardContent {
        fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
            with_default_slot(out, cx, "section", &[])
        }
    }

    #[derive(serde::Deserialize, oxblade::Shape)]
    pub(super) struct CardFooter {}

    #[oxblade::component("basecoat::card.footer")]
    impl CardFooter {
        fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
            with_default_slot(out, cx, "footer", &[])
        }
    }
}

#[derive(serde::Deserialize, oxblade::Shape)]
struct Accordion {
    #[serde(default)]
    multiple: bool,
}

#[oxblade::component("basecoat::accordion")]
impl Accordion {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        with_default_slot(
            out,
            cx,
            "section",
            &[
                ("class", Text("accordion")),
                ("data-multiple", Bool(self.multiple)),
            ],
        )
    }
}

#[derive(serde::Deserialize, oxblade::Shape)]
struct AccordionItem {
    title: Option<String>,
    #[serde(default)]
    open: bool,
    #[serde(default)]
    disabled: bool,
}

#[oxblade::component("basecoat::accordion.item")]
impl AccordionItem {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        open(
            out,
            cx,
            "details",
            &[
                ("class", Text("group border-b last:border-b-0")),
                ("open", Bool(self.open && !self.disabled)),
                ("aria-disabled", self.disabled.then_some("true").into()),
            ],
        )?;
        out.raw("<summary><h2>")?;
        write_slot_or_prop(out, cx, "title", self.title.as_deref())?;
        out.raw("</h2>")?;
        out.raw(icons::CHEVRON_DOWN)?;
        out.raw("</summary><section>")?;
        write_slot(out, cx, "slot")?;
        out.raw("</section></details>")
    }
}

#[derive(serde::Deserialize, oxblade::Shape)]
struct Collapsible {
    title: Option<String>,
    #[serde(default)]
    open: bool,
}

#[oxblade::component("basecoat::collapsible")]
impl Collapsible {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        open(out, cx, "details", &[("open", Bool(self.open))])?;
        out.raw("<summary>")?;
        write_slot_or_prop(out, cx, "trigger", self.title.as_deref())?;
        out.raw("</summary>")?;
        write_slot(out, cx, "slot")?;
        close(out, "details")
    }
}

#[derive(serde::Deserialize, oxblade::Shape)]
struct Separator {
    orientation: Option<String>,
    #[serde(default)]
    decorative: bool,
}

#[oxblade::component("basecoat::separator")]
impl Separator {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        let orientation = choice(
            self.orientation.as_deref(),
            &["horizontal", "vertical"],
            "invalid separator orientation",
        )?;
        let vertical = orientation == Some("vertical");
        open(
            out,
            cx,
            "hr",
            &[
                ("role", Text(if self.decorative { "none" } else { "separator" })),
                (
                    "aria-orientation",
                    (vertical && !self.decorative).then_some("vertical").into(),
                ),
            ],
        )
    }
}

#[derive(serde::Deserialize, oxblade::Shape)]
struct ScrollArea {
    label: Option<String>,
}

#[oxblade::component("basecoat::scroll-area")]
impl ScrollArea {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        with_default_slot(
            out,
            cx,
            "div",
            &[
                ("class", Text("scrollbar")),
                ("role", Text("region")),
                ("tabindex", Text("0")),
                ("aria-label", self.label.as_deref().into()),
            ],
        )
    }
}

#[derive(serde::Deserialize, serde::Serialize, oxblade::Shape)]
#[serde(untagged)]
enum Ratio {
    Text(String),
    Number(f64),
}

#[derive(serde::Deserialize, oxblade::Shape)]
struct AspectRatio {
    ratio: Option<Ratio>,
}

#[oxblade::component("basecoat::aspect-ratio")]
impl AspectRatio {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        let ratio = match &self.ratio {
            Some(Ratio::Text(ratio)) => Some(std::borrow::Cow::Borrowed(ratio.trim())),
            Some(Ratio::Number(ratio)) => Some(std::borrow::Cow::Owned(ratio.to_string())),
            None => None,
        };
        let (class, style) = match ratio.as_deref() {
            None => (None, None),
            Some("video") => (Some("aspect-video"), None),
            Some("square") => (Some("aspect-square"), None),
            Some(ratio) => (None, Some(ratio_style(ratio)?)),
        };
        with_default_slot(
            out,
            cx,
            "div",
            &[("class", class.into()), ("style", style.as_deref().into())],
        )
    }
}

fn ratio_style(ratio: &str) -> Result<String> {
    fn positive_decimal(text: &str) -> bool {
        !text.ends_with('.')
            && text.bytes().all(|byte| byte.is_ascii_digit() || byte == b'.')
            && text
                .parse::<f64>()
                .is_ok_and(|value| value.is_finite() && value > 0.0)
    }

    if let Some((width, height)) = ratio.split_once('/') {
        let (width, height) = (width.trim(), height.trim());
        if positive_decimal(width) && positive_decimal(height) {
            return Ok(format!("aspect-ratio: {width} / {height}"));
        }
    } else if positive_decimal(ratio) {
        return Ok(format!("aspect-ratio: {ratio}"));
    }
    Err(Error::InvalidConfig("aspect ratio must be video, square, or a positive numeric ratio").into())
}

#[derive(serde::Deserialize, oxblade::Shape)]
struct Direction {
    dir: Option<String>,
    lang: Option<String>,
}

#[oxblade::component("basecoat::direction")]
impl Direction {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        let dir = choice(
            self.dir.as_deref(),
            &["rtl", "ltr", "auto"],
            "invalid text direction",
        )?
        .unwrap_or("rtl");
        with_default_slot(
            out,
            cx,
            "div",
            &[("dir", Text(dir)), ("lang", self.lang.as_deref().into())],
        )
    }
}

#[derive(serde::Deserialize, oxblade::Shape)]
struct Item {
    variant: Option<String>,
    size: Option<String>,
    title: Option<String>,
    description: Option<String>,
}

#[oxblade::component("basecoat::item")]
impl Item {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        let variant = choice(
            self.variant.as_deref(),
            &["default", "outline", "muted"],
            "invalid item variant",
        )?;
        let size = choice(self.size.as_deref(), &["default", "sm"], "invalid item size")?;
        open(
            out,
            cx,
            "article",
            &[
                ("class", Text("item")),
                ("data-variant", variant.into()),
                ("data-size", size.into()),
            ],
        )?;
        wrapped(out, cx, "figure", "media", None)?;
        out.raw("<section>")?;
        wrapped(out, cx, "h3", "title", self.title.as_deref())?;
        wrapped(out, cx, "p", "description", self.description.as_deref())?;
        write_slot(out, cx, "slot")?;
        out.raw("</section>")?;
        wrapped(out, cx, "aside", "actions", None)?;
        close(out, "article")
    }
}
