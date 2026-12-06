use oxblade::{
    Shape,
    error::Result,
    extend::{ComponentContext, Output},
    render::components::{ClassComponent, ComponentRegistration, ComponentRender, construct},
    value::ValueMap,
};

use super::{choice, close, open};
use crate::{
    Error,
    html::{AttrDefault::Text, MAX_ITEMS, validate_url, write_slot},
    icons,
};

pub(super) const REGISTRATIONS: &[ComponentRegistration] = &[
    ComponentRegistration {
        name: "basecoat::breadcrumb",
        fields: Breadcrumb::deserialize_shape,
        construct: construct::<Breadcrumb>,
    },
    ComponentRegistration {
        name: "basecoat::pagination",
        fields: Pagination::deserialize_shape,
        construct: construct::<Pagination>,
    },
];

#[derive(serde::Deserialize, Shape)]
struct BreadcrumbEntry {
    label: String,
    href: Option<String>,
    #[serde(default)]
    current: bool,
}

#[derive(serde::Deserialize, Shape)]
struct Breadcrumb {
    items: Option<Vec<BreadcrumbEntry>>,
    separator: Option<String>,
}

impl ClassComponent for Breadcrumb {
    fn fields<'a>(&self) -> Result<ValueMap<'a>> {
        Ok(ValueMap::new())
    }

    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<ComponentRender> {
        let separator = choice(
            self.separator.as_deref(),
            &["chevron", "slash"],
            "invalid breadcrumb separator",
        )?;
        open(
            out,
            cx,
            "nav",
            &[("class", Text("breadcrumb")), ("aria-label", Text("Breadcrumb"))],
        )?;
        if let Some(items) = &self.items {
            write_breadcrumb_items(out, items, separator == Some("slash"))?;
        } else {
            write_slot(out, cx, "slot")?;
        }
        close(out, "nav")?;
        Ok(ComponentRender::Direct)
    }
}

fn write_breadcrumb_items(out: &mut Output, items: &[BreadcrumbEntry], slash: bool) -> Result<()> {
    if items.len() > MAX_ITEMS {
        return Err(Error::LimitExceeded("too many breadcrumb items").into());
    }
    let mut marked = items.iter().enumerate().filter(|(_, item)| item.current);
    let current_index = marked
        .next()
        .map(|(index, _)| index)
        .or_else(|| items.len().checked_sub(1));
    if marked.next().is_some() {
        return Err(Error::InvalidConfig("only one breadcrumb item may be current").into());
    }

    out.raw("<ol>")?;
    for (index, item) in items.iter().enumerate() {
        let href = item.href.as_deref().map(validate_url).transpose()?;
        if index != 0 {
            out.raw(r#"<li aria-hidden="true">"#)?;
            if slash {
                out.raw("/")?;
            } else {
                write_directional_icon(out, icons::CHEVRON_RIGHT, " data-rtl-flip")?;
            }
            out.raw("</li>")?;
        }
        out.raw("<li>")?;
        if current_index == Some(index) {
            out.raw(r#"<span aria-current="page">"#)?;
            out.escaped(&item.label)?;
            out.raw("</span>")?;
        } else if let Some(href) = href {
            out.raw(r#"<a href=""#)?;
            out.escaped(href)?;
            out.raw(r#"">"#)?;
            out.escaped(&item.label)?;
            out.raw("</a>")?;
        } else {
            out.raw("<span>")?;
            out.escaped(&item.label)?;
            out.raw("</span>")?;
        }
        out.raw("</li>")?;
    }
    out.raw("</ol>")
}

#[derive(serde::Deserialize, Shape)]
struct Pagination {
    current: Option<usize>,
    total: Option<usize>,
    base_url: Option<String>,
    previous_url: Option<String>,
    next_url: Option<String>,
    previous_label: Option<String>,
    next_label: Option<String>,
}

impl ClassComponent for Pagination {
    fn fields<'a>(&self) -> Result<ValueMap<'a>> {
        Ok(ValueMap::new())
    }

    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<ComponentRender> {
        let base = self
            .base_url
            .as_deref()
            .map(validate_url)
            .transpose()?
            .unwrap_or("");
        let previous = self.previous_url.as_deref().map(validate_url).transpose()?;
        let next = self.next_url.as_deref().map(validate_url).transpose()?;
        let current = self.current.unwrap_or(1);
        if self.total.is_some_and(|total| total > MAX_ITEMS) {
            return Err(Error::LimitExceeded("too many pagination pages").into());
        }
        if current == 0 || self.total.is_some_and(|total| current > total) {
            return Err(Error::InvalidConfig("pagination requires 1 <= current <= total").into());
        }

        open(
            out,
            cx,
            "nav",
            &[
                ("role", Text("navigation")),
                ("aria-label", Text("pagination")),
                ("class", Text("mx-auto flex w-full justify-center")),
            ],
        )?;
        if self.total.is_some() || previous.is_some() || next.is_some() {
            out.raw(r#"<ul class="flex flex-row items-center gap-1">"#)?;
            let previous_page = self
                .total
                .filter(|_| current > 1)
                .map(|_| page_url(base, current - 1));
            let next_page = self
                .total
                .filter(|total| current < *total)
                .map(|_| page_url(base, current + 1));
            if let Some(url) = previous.or(previous_page.as_deref()) {
                write_page_control(
                    out,
                    url,
                    self.previous_label.as_deref().unwrap_or("Previous"),
                    true,
                )?;
            }
            if let Some(total) = self.total {
                write_page_numbers(out, base, current, total)?;
            }
            if let Some(url) = next.or(next_page.as_deref()) {
                write_page_control(out, url, self.next_label.as_deref().unwrap_or("Next"), false)?;
            }
            out.raw("</ul>")?;
        } else {
            write_slot(out, cx, "slot")?;
        }
        close(out, "nav")?;
        Ok(ComponentRender::Direct)
    }
}

fn page_url(base: &str, page: usize) -> String {
    let (base, fragment) = base
        .split_once('#')
        .map_or((base, None), |(base, fragment)| (base, Some(fragment)));
    let (path, query) = base.split_once('?').unwrap_or((base, ""));
    let query = query
        .split('&')
        .filter(|pair| !pair.is_empty() && pair.split('=').next() != Some("page"))
        .collect::<Vec<_>>()
        .join("&");
    let mut href = if query.is_empty() {
        format!("{path}?page={page}")
    } else {
        format!("{path}?{query}&page={page}")
    };
    if let Some(fragment) = fragment {
        href.push('#');
        href.push_str(fragment);
    }
    href
}

fn write_link_start(out: &mut Output, url: &str, attributes: &str) -> Result<()> {
    out.raw(r#"<li><a href=""#)?;
    out.escaped(validate_url(url)?)?;
    out.raw(r#"" class="btn""#)?;
    out.raw(attributes)?;
    out.raw(">")
}

fn write_page_control(out: &mut Output, url: &str, label: &str, previous: bool) -> Result<()> {
    write_link_start(out, url, r#" data-variant="ghost""#)?;
    if previous {
        write_directional_icon(out, icons::CHEVRON_LEFT, r#" class="rtl:rotate-180""#)?;
    }
    out.raw("<span>")?;
    out.escaped(label)?;
    out.raw("</span>")?;
    if !previous {
        write_directional_icon(out, icons::CHEVRON_RIGHT, r#" class="rtl:rotate-180""#)?;
    }
    out.raw("</a></li>")
}

fn write_page_numbers(out: &mut Output, base: &str, current: usize, total: usize) -> Result<()> {
    let mut previous = 0;
    for page in (1..=total).filter(|page| *page == 1 || *page == total || page.abs_diff(current) <= 1) {
        match page - previous {
            1 => {}
            2 => write_page_number(out, base, page - 1, false)?,
            _ => {
                out.raw(r#"<li aria-hidden="true"><div class="size-9 flex items-center justify-center [&>svg]:size-4 [&>svg]:shrink-0">"#)?;
                out.raw(icons::ELLIPSIS)?;
                out.raw("</div></li>")?;
            }
        }
        write_page_number(out, base, page, page == current)?;
        previous = page;
    }
    Ok(())
}

fn write_page_number(out: &mut Output, base: &str, page: usize, current: bool) -> Result<()> {
    let attributes = if current {
        r#" data-variant="outline" data-size="icon" aria-current="page""#
    } else {
        r#" data-variant="ghost" data-size="icon""#
    };
    write_link_start(out, &page_url(base, page), attributes)?;
    out.raw(&page.to_string())?;
    out.raw("</a></li>")
}

fn write_directional_icon(out: &mut Output, icon: &str, attributes: &str) -> Result<()> {
    if let Some(rest) = icon.strip_prefix("<svg") {
        out.raw("<svg")?;
        out.raw(attributes)?;
        out.raw(rest)
    } else {
        out.raw(icon)
    }
}
