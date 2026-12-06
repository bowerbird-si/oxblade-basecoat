use oxblade::{
    attributes::AttributeValue,
    error::Result,
    extend::{ComponentContext, Output},
    render::components::ComponentRegistration,
};

use super::{choice, close};
use crate::{
    Error,
    html::{
        AttrDefault, AttrDefault::Text, MAX_DEPTH, validate_id, validate_url, write_slot, write_slot_or_prop,
    },
    icons,
};

pub(super) const REGISTRATIONS: &[ComponentRegistration] = &[
    Table::OXBLADE_COMPONENT,
    elements::TableHead::OXBLADE_COMPONENT,
    elements::TableBody::OXBLADE_COMPONENT,
    elements::TableFoot::OXBLADE_COMPONENT,
    elements::TableRow::OXBLADE_COMPONENT,
    TableHeaderCell::OXBLADE_COMPONENT,
    elements::TableCell::OXBLADE_COMPONENT,
    Avatar::OXBLADE_COMPONENT,
    elements::AvatarGroup::OXBLADE_COMPONENT,
    elements::Kbd::OXBLADE_COMPONENT,
    Carousel::OXBLADE_COMPONENT,
    CodeBlock::OXBLADE_COMPONENT,
    Chart::OXBLADE_COMPONENT,
    Attachment::OXBLADE_COMPONENT,
    Bubble::OXBLADE_COMPONENT,
    Message::OXBLADE_COMPONENT,
    Trace::OXBLADE_COMPONENT,
];

fn validate_attribute_id(mut value: &AttributeValue) -> Result<()> {
    for _ in 0..=MAX_DEPTH {
        match value {
            AttributeValue::Text(text)
            | AttributeValue::Html(text)
            | AttributeValue::Stringable(text)
            | AttributeValue::Escapable { text, .. } => return validate_id(text).map(|_| ()),
            AttributeValue::Prepended(inner) => value = inner,
            _ => return Ok(()), // Other scalar IDs serialize to whitespace-free tokens.
        }
    }
    Err(Error::LimitExceeded("attribute value nested too deeply").into())
}

fn open(
    out: &mut Output,
    cx: &ComponentContext<'_, '_>,
    tag: &str,
    defaults: &[(&str, AttrDefault<'_>)],
) -> Result<()> {
    for (name, value) in cx.attributes() {
        if name.eq_ignore_ascii_case("id") {
            validate_attribute_id(value)?;
        }
    }
    super::open(out, cx, tag, defaults)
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

fn has_slot(cx: &ComponentContext<'_, '_>, name: &str) -> bool {
    !cx.slots().text(name).is_empty()
}

fn wrapped_slot(out: &mut Output, cx: &ComponentContext<'_, '_>, name: &str, tag: &str) -> Result<()> {
    if has_slot(cx, name) {
        out.raw("<")?;
        out.raw(tag)?;
        out.raw(">")?;
        write_slot(out, cx, name)?;
        close(out, tag)?;
    }
    Ok(())
}

#[derive(serde::Deserialize, oxblade::Shape)]
struct Table {
    caption: Option<String>,
}

#[oxblade::component("basecoat::table")]
impl Table {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        write_slot(out, cx, "toolbar")?;
        out.raw(r#"<div class="table-container">"#)?;
        open(out, cx, "table", &[("class", Text("table"))])?;
        if self.caption.is_some() || has_slot(cx, "caption") {
            out.raw("<caption>")?;
            write_slot_or_prop(out, cx, "caption", self.caption.as_deref())?;
            close(out, "caption")?;
        }
        wrapped_slot(out, cx, "head", "thead")?;
        write_slot(out, cx, "slot")?;
        wrapped_slot(out, cx, "foot", "tfoot")?;
        out.raw("</table></div>")?;
        write_slot(out, cx, "pagination")?;
        Ok(())
    }
}

// oxblade 0.3.4 generates an unused mutable binding for a prop-free component.
#[allow(unused_mut)]
mod elements {
    use super::*;

    macro_rules! element {
        ($name:ident, $component:literal, $tag:literal, $defaults:expr) => {
            #[derive(serde::Deserialize, oxblade::Shape)]
            pub(super) struct $name {}

            #[oxblade::component($component)]
            impl $name {
                fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
                    with_default_slot(out, cx, $tag, $defaults)
                }
            }
        };
    }

    element!(TableHead, "basecoat::table.head", "thead", &[]);
    element!(TableBody, "basecoat::table.body", "tbody", &[]);
    element!(TableFoot, "basecoat::table.foot", "tfoot", &[]);
    element!(TableRow, "basecoat::table.row", "tr", &[]);
    element!(TableCell, "basecoat::table.td", "td", &[]);
    element!(
        AvatarGroup,
        "basecoat::avatar-group",
        "div",
        &[("class", Text("avatar-group"))]
    );
    element!(Kbd, "basecoat::kbd", "kbd", &[("class", Text("kbd"))]);
}

#[derive(serde::Deserialize, oxblade::Shape)]
struct TableHeaderCell {
    scope: Option<String>,
}

#[oxblade::component("basecoat::table.th")]
impl TableHeaderCell {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        let scope = choice(
            self.scope.as_deref(),
            &["col", "row", "colgroup", "rowgroup"],
            "invalid table header scope",
        )?
        .unwrap_or("col");
        with_default_slot(out, cx, "th", &[("scope", Text(scope))])
    }
}

#[derive(serde::Deserialize, oxblade::Shape)]
struct Avatar {
    size: Option<String>,
    src: Option<String>,
    alt: Option<String>,
    fallback: Option<String>,
}

#[oxblade::component("basecoat::avatar")]
impl Avatar {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        let size = choice(self.size.as_deref(), &["sm", "lg"], "invalid avatar size")?;
        let src = self.src.as_deref().map(validate_url).transpose()?;
        open(
            out,
            cx,
            "span",
            &[("class", Text("avatar")), ("data-size", size.into())],
        )?;
        if let Some(src) = src {
            out.raw(r#"<img src=""#)?;
            out.escaped(src)?;
            out.raw(r#"" alt=""#)?;
            out.escaped(self.alt.as_deref().unwrap_or_default())?;
            out.raw(r#"" />"#)?;
        }
        if self.fallback.is_some() || has_slot(cx, "fallback") {
            out.raw("<span>")?;
            write_slot_or_prop(out, cx, "fallback", self.fallback.as_deref())?;
            close(out, "span")?;
        }
        write_slot(out, cx, "slot")?;
        if cx.data().contains_key("badge") {
            out.raw(r#"<span class="avatar-badge">"#)?;
            write_slot(out, cx, "badge")?;
            close(out, "span")?;
        }
        close(out, "span")
    }
}

#[derive(serde::Deserialize, oxblade::Shape)]
struct Carousel {
    label: Option<String>,
    #[serde(default)]
    controls: bool,
}

#[oxblade::component("basecoat::carousel")]
impl Carousel {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        open(
            out,
            cx,
            "div",
            &[
                ("class", Text("carousel")),
                ("role", Text("region")),
                ("aria-roledescription", Text("carousel")),
                ("aria-label", self.label.as_deref().into()),
            ],
        )?;
        out.raw(r#"<ul role="list" class="scrollbar" tabindex="0" aria-label="Slides">"#)?;
        write_slot(out, cx, "slot")?;
        close(out, "ul")?;
        if self.controls {
            out.raw(r#"<button type="button" class="btn absolute inset-y-0 -start-12 my-auto" data-variant="outline" data-size="icon-sm" aria-label="Previous slide" hidden>"#)?;
            carousel_icon(out, icons::CHEVRON_LEFT)?;
            out.raw(r#"</button><button type="button" class="btn absolute inset-y-0 -end-12 my-auto" data-variant="outline" data-size="icon-sm" aria-label="Next slide" hidden>"#)?;
            carousel_icon(out, icons::CHEVRON_RIGHT)?;
            close(out, "button")?;
        }
        close(out, "div")
    }
}

fn carousel_icon(out: &mut Output, svg: &str) -> Result<()> {
    if let Some(rest) = svg.strip_prefix("<svg") {
        out.raw(r#"<svg class="rtl:rotate-180""#)?;
        out.raw(rest)
    } else {
        out.raw(svg)
    }
}

#[derive(serde::Deserialize, oxblade::Shape)]
struct CodeBlock {
    filename: Option<String>,
    title: Option<String>,
    language: Option<String>,
    copy: Option<bool>,
    code: Option<String>,
}

#[oxblade::component("basecoat::code-block")]
impl CodeBlock {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        let title = self.title.as_deref().or(self.filename.as_deref());
        let header = title.is_some() || has_slot(cx, "title");
        open(out, cx, "div", &[("class", Text("code-block"))])?;
        if header {
            out.raw("<header><span>")?;
            write_slot_or_prop(out, cx, "title", title)?;
            close(out, "span")?;
        }
        if self.copy.unwrap_or(true) {
            out.raw(r#"<div><button type="button" class="btn" data-variant="ghost" data-size="icon-xs" data-copy aria-label="Copy code" title="Copy code">"#)?;
            out.raw(icons::COPY)?;
            out.raw(icons::CHECK)?;
            out.raw("</button></div>")?;
        }
        if header {
            close(out, "header")?;
        }
        out.raw(r#"<pre class="scrollbar" tabindex="0" aria-label=""#)?;
        out.escaped(title.unwrap_or("Code"))?;
        out.raw(r#""><code"#)?;
        if let Some(language) = self.language.as_deref().filter(|value| !value.is_empty()) {
            out.raw(r#" class="language-"#)?;
            out.escaped(language)?;
            out.raw("\"")?;
        }
        out.raw(">")?;
        write_slot_or_prop(out, cx, "slot", self.code.as_deref())?;
        out.raw("</code></pre></div>")
    }
}

#[derive(serde::Deserialize, oxblade::Shape)]
struct Chart {
    id: Option<String>,
    label: Option<String>,
}

#[oxblade::component("basecoat::chart")]
impl Chart {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        let id = self.id.as_deref().map(validate_id).transpose()?;
        // Width and height are native canvas attributes forwarded through the bag.
        with_default_slot(
            out,
            cx,
            "canvas",
            &[
                ("id", id.into()),
                ("role", Text("img")),
                ("aria-label", self.label.as_deref().into()),
            ],
        )
    }
}

#[derive(serde::Deserialize, oxblade::Shape)]
struct Attachment {
    href: Option<String>,
    name: Option<String>,
    meta: Option<String>,
    size: Option<String>,
}

#[oxblade::component("basecoat::attachment")]
impl Attachment {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        let href = self.href.as_deref().map(validate_url).transpose()?;
        let name = self.name.as_deref();
        let meta = self.meta.as_deref().or(self.size.as_deref());
        open(out, cx, "div", &[("class", Text("attachment"))])?;
        if has_slot(cx, "icon") {
            out.raw(r#"<figure aria-hidden="true">"#)?;
            write_slot(out, cx, "icon")?;
            close(out, "figure")?;
        }
        if name.is_some()
            || meta.is_some()
            || has_slot(cx, "name")
            || has_slot(cx, "meta")
            || has_slot(cx, "slot")
        {
            out.raw("<section>")?;
            if name.is_some() || has_slot(cx, "name") {
                out.raw(r#"<p dir="auto">"#)?;
                write_slot_or_prop(out, cx, "name", name)?;
                close(out, "p")?;
            }
            if meta.is_some() || has_slot(cx, "meta") {
                out.raw("<p>")?;
                write_slot_or_prop(out, cx, "meta", meta)?;
                close(out, "p")?;
            }
            write_slot(out, cx, "slot")?;
            close(out, "section")?;
        }
        if let Some(href) = href {
            out.raw(r#"<a href=""#)?;
            out.escaped(href)?;
            out.raw(r#"" aria-label="Open "#)?;
            out.escaped(name.filter(|value| !value.is_empty()).unwrap_or("attachment"))?;
            out.raw(r#""></a>"#)?;
        }
        wrapped_slot(out, cx, "actions", "div")?;
        close(out, "div")
    }
}

fn alignment(value: Option<&str>) -> Result<AttrDefault<'_>> {
    Ok(
        choice(value, &["start", "end"], "invalid message or bubble alignment")?
            .filter(|value| *value == "end")
            .into(),
    )
}

#[derive(serde::Deserialize, oxblade::Shape)]
struct Bubble {
    align: Option<String>,
    variant: Option<String>,
}

#[oxblade::component("basecoat::bubble")]
impl Bubble {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        let variant = choice(
            self.variant.as_deref(),
            &[
                "default",
                "secondary",
                "muted",
                "tinted",
                "outline",
                "destructive",
                "ghost",
            ],
            "invalid bubble variant",
        )?;
        with_default_slot(
            out,
            cx,
            "div",
            &[
                ("class", Text("bubble")),
                ("data-align", alignment(self.align.as_deref())?),
                ("data-variant", variant.into()),
            ],
        )
    }
}

#[derive(serde::Deserialize, oxblade::Shape)]
struct Message {
    align: Option<String>,
}

#[oxblade::component("basecoat::message")]
impl Message {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        open(
            out,
            cx,
            "li",
            &[
                ("class", Text("message")),
                ("data-align", alignment(self.align.as_deref())?),
            ],
        )?;
        write_slot(out, cx, "avatar")?;
        out.raw("<div>")?;
        wrapped_slot(out, cx, "header", "header")?;
        write_slot(out, cx, "slot")?;
        wrapped_slot(out, cx, "footer", "footer")?;
        out.raw("</div></li>")
    }
}

#[derive(serde::Deserialize, oxblade::Shape)]
struct Trace {
    label: Option<String>,
}

#[oxblade::component("basecoat::trace")]
impl Trace {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        with_default_slot(
            out,
            cx,
            "ol",
            &[
                ("class", Text("trace")),
                ("role", Text("list")),
                ("aria-label", self.label.as_deref().into()),
            ],
        )
    }
}
