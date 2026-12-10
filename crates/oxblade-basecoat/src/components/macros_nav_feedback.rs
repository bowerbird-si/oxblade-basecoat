//! Navigation and feedback markup based on the Basecoat 1.3.0 Nunjucks macros (MIT).

use indexmap::IndexMap;
use oxblade::{
    attributes::{AttributeBag, AttributeValue},
    encode::e,
    error::Result,
    extend::{ComponentContext, Output},
    render::components::ComponentRegistration,
};
use serde::Deserialize;
use serde_json::Value;

use super::{choice, close};
use crate::{
    Error,
    error::render_error,
    html::{
        AttrDefault::{self, Bool, Omit, Text},
        MAX_DEPTH, MAX_ITEMS, is_allowed_secondary_attr, merge_attributes, render_secondary_attrs,
        validate_attr_name, validate_id, validate_url, write_slot, write_slot_or_prop,
    },
    icons,
};

pub(super) const REGISTRATIONS: &[ComponentRegistration] = &[
    DropdownMenu::OXBLADE_COMPONENT,
    DropdownItem::OXBLADE_COMPONENT,
    Tabs::OXBLADE_COMPONENT,
    Tab::OXBLADE_COMPONENT,
    TabPanel::OXBLADE_COMPONENT,
    Sidebar::OXBLADE_COMPONENT,
    SidebarGroup::OXBLADE_COMPONENT,
    SidebarItem::OXBLADE_COMPONENT,
    Command::OXBLADE_COMPONENT,
    CommandDialog::OXBLADE_COMPONENT,
    Toaster::OXBLADE_COMPONENT,
    Toast::OXBLADE_COMPONENT,
];

type Attrs = IndexMap<String, Value>;
type Defaults<'a> = [(&'a str, AttrDefault<'a>)];

fn when(flag: bool, value: &str) -> AttrDefault<'_> {
    flag.then_some(value).into()
}

fn nonempty(value: Option<&str>) -> Option<&str> {
    value.filter(|text| !text.is_empty())
}

fn tag(out: &mut Output, name: &str, attrs: &str) -> Result<()> {
    out.raw("<")?;
    out.raw(name)?;
    if !attrs.is_empty() {
        out.raw(" ")?;
        out.raw(attrs)?;
    }
    out.raw(">")
}

// Component-owned relationships and state must survive attribute forwarding, even when omitted.
fn reserved(name: &str, defaults: &Defaults<'_>) -> bool {
    defaults.iter().any(|(key, _)| {
        key.eq_ignore_ascii_case(name)
            && !matches!(
                *key,
                "class" | "aria-label" | "aria-orientation" | "autocomplete" | "autocorrect" | "spellcheck"
            )
    })
}

fn check_map(attrs: &Attrs, defaults: &Defaults<'_>) -> Result<()> {
    limit_items(attrs.len())?;
    for (name, value) in attrs {
        let owned = reserved(name, defaults);
        if name.eq_ignore_ascii_case("id") && (!owned || !value.is_null()) {
            let id = validate_id(value.as_str().ok_or(Error::InvalidId)?)?;
            if defaults
                .iter()
                .any(|(name, attr)| matches!(attr, Text(expected) if *name == "id" && id != *expected))
            {
                return Err(Error::InvalidConfig("an attribute cannot replace a component ID").into());
            }
        }
        validate_attr_name(name)?;
        if !owned && !is_allowed_secondary_attr(name) {
            return Err(Error::DisallowedAttribute(name.clone()).into());
        }
        if value.is_array() || value.is_object() {
            return Err(Error::InvalidAttributeValue.into());
        }
        if ["href", "src"].iter().any(|key| name.eq_ignore_ascii_case(key)) {
            match value {
                Value::Null | Value::Bool(false) => {}
                Value::String(url) => {
                    validate_url(url)?;
                }
                _ => return Err(Error::UnsafeUrl.into()),
            }
        }
    }
    Ok(())
}

fn secondary(out: &mut Output, name: &str, attrs: Option<&Attrs>, defaults: &Defaults<'_>) -> Result<()> {
    let mut supplied = Attrs::new();
    if let Some(attrs) = attrs {
        check_map(attrs, defaults)?;
        supplied.extend(
            attrs
                .iter()
                .filter(|(name, _)| !reserved(name, defaults))
                .map(|(name, value)| (name.clone(), value.clone())),
        );
    }
    tag(out, name, &render_secondary_attrs(&supplied, defaults)?)
}

fn root(
    out: &mut Output,
    cx: &ComponentContext<'_, '_>,
    name: &str,
    attrs: &Attrs,
    defaults: &Defaults<'_>,
) -> Result<()> {
    check_map(attrs, defaults)?;
    limit_items(cx.attributes().all().len())?;
    // The primary bag holds Blade-escaped strings. Protect data-map text before combining the bags.
    let mapped: IndexMap<_, _> = attrs
        .iter()
        .filter(|(name, _)| !reserved(name, defaults))
        .map(|(name, value)| {
            let value = match value {
                Value::String(text) => AttributeValue::Text(e(text)),
                Value::Bool(flag) if name.to_ascii_lowercase().starts_with("aria-") => {
                    AttributeValue::Text(flag.to_string())
                }
                Value::Bool(flag) => AttributeValue::Bool(*flag),
                Value::Number(number) => AttributeValue::Text(number.to_string()),
                _ => AttributeValue::Null,
            };
            (name.to_ascii_lowercase(), value)
        })
        .collect();
    let template = AttributeBag::new(
        cx.attributes()
            .into_iter()
            .filter(|(key, _)| {
                !(reserved(key, defaults) || (name == "dialog" && key.to_ascii_lowercase().starts_with("on")))
            })
            .map(|(key, value)| (key.to_ascii_lowercase(), value.clone()))
            .collect(),
    );
    let merged = template.merge(&mapped, false).map_err(render_error)?;
    tag(out, name, &merge_attributes(&merged, defaults)?)
}

fn limit_items(count: usize) -> Result<()> {
    if count > MAX_ITEMS {
        return Err(Error::LimitExceeded("too many navigation or feedback entries").into());
    }
    Ok(())
}

fn text(value: &Value) -> Result<Option<&str>> {
    match value {
        Value::Null => Ok(None),
        Value::String(value) => Ok(Some(value)),
        _ => Err(Error::InvalidConfig("expected a string in component data").into()),
    }
}

fn object(value: &Value) -> Result<()> {
    if !value.is_object() {
        return Err(Error::InvalidConfig("expected an object in component data").into());
    }
    Ok(())
}

fn item_attrs(value: &Value) -> Result<Option<Attrs>> {
    match value {
        Value::Null => Ok(None),
        Value::Object(attrs) => {
            limit_items(attrs.len())?;
            if attrs.values().any(|value| value.is_array() || value.is_object()) {
                return Err(Error::InvalidAttributeValue.into());
            }
            Ok(Some(
                attrs
                    .iter()
                    .map(|(key, value)| (key.clone(), value.clone()))
                    .collect(),
            ))
        }
        _ => Err(Error::InvalidConfig("expected an attribute map").into()),
    }
}

fn nested(value: &Value) -> Result<&[Value]> {
    match value {
        Value::Null => Ok(&[]),
        Value::Array(values) => Ok(values),
        _ => Err(Error::InvalidConfig("expected a list of nested items").into()),
    }
}

fn link<'a>(value: &'a Value, preferred: &str, alternate: &str) -> Result<Option<&'a str>> {
    let preferred = text(&value[preferred])?.map(validate_url).transpose()?;
    let alternate = text(&value[alternate])?.map(validate_url).transpose()?;
    Ok(preferred.or(alternate))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tree {
    Dropdown,
    Command,
    Sidebar,
}

fn menu_content(
    out: &mut Output,
    cx: &ComponentContext<'_, '_>,
    items: Option<&[Value]>,
    prefix: &str,
    tree: Tree,
) -> Result<()> {
    if let Some(items) = items.filter(|items| !items.is_empty()) {
        let mut remaining = MAX_ITEMS;
        render_tree(out, items, prefix, tree, 0, &mut remaining)?;
    } else {
        write_slot(out, cx, "slot")?;
    }
    Ok(())
}

fn render_tree(
    out: &mut Output,
    items: &[Value],
    prefix: &str,
    tree: Tree,
    depth: usize,
    remaining: &mut usize,
) -> Result<()> {
    if items.is_empty() {
        return Ok(());
    }
    if depth > MAX_DEPTH {
        return Err(Error::LimitExceeded("navigation items nested too deeply").into());
    }
    *remaining = remaining
        .checked_sub(items.len())
        .ok_or(Error::LimitExceeded("too many navigation items"))?;
    for (index, item) in items.iter().enumerate() {
        object(item)?;
        let id = format!("{prefix}-{}", index + 1);
        match text(&item["type"])? {
            Some("group") => {
                let fallback_id = format!("group-label-{id}");
                let label_id = text(&item["id"])?
                    .map(validate_id)
                    .transpose()?
                    .unwrap_or(&fallback_id);
                let label = text(&item["label"])?;
                let attrs = item_attrs(&item["attrs"])?;
                if tree == Tree::Sidebar {
                    sidebar_group_start(out, None, attrs.as_ref(), Some(label_id), label)?;
                } else {
                    secondary(
                        out,
                        "div",
                        attrs.as_ref(),
                        &[("role", Text("group")), ("aria-labelledby", Text(label_id))],
                    )?;
                    let heading = if tree == Tree::Command { "span" } else { "div" };
                    secondary(
                        out,
                        heading,
                        None,
                        &[("role", Text("heading")), ("id", Text(label_id))],
                    )?;
                    out.escaped(label.unwrap_or_default())?;
                    close(out, heading)?;
                }
                render_tree(out, nested(&item["items"])?, &id, tree, depth + 1, remaining)?;
                if tree == Tree::Sidebar {
                    close(out, "ul")?;
                }
                close(out, "div")?;
            }
            Some("separator") => out.raw(r#"<hr role="separator">"#)?,
            Some("submenu") if tree == Tree::Sidebar => {
                sidebar_submenu_start(out, item, &id)?;
                render_tree(out, nested(&item["items"])?, &id, tree, depth + 1, remaining)?;
                out.raw("</ul></details></li>")?;
            }
            None | Some("" | "item") if tree == Tree::Sidebar => sidebar_tree_item(out, item)?,
            None | Some("" | "item") => menu_tree_item(out, item, &id, tree)?,
            _ => {}
        }
    }
    Ok(())
}

fn item_icon(out: &mut Output, item: &Value) -> Result<()> {
    out.escaped(text(&item["icon"])?.unwrap_or_default())
}

fn menu_tree_item(out: &mut Output, item: &Value, id: &str, tree: Tree) -> Result<()> {
    let href = link(item, "url", "href")?;
    let tag = if href.is_some() { "a" } else { "div" };
    let keyword = if tree == Tree::Command {
        nonempty(text(&item["keywords"])?)
    } else {
        None
    };
    let attrs = item_attrs(&item["attrs"])?;
    let disabled = item["disabled"].as_bool().unwrap_or(false);
    let mut defaults = vec![
        ("id", Text(id)),
        ("role", Text("menuitem")),
        ("href", href.into()),
    ];
    if let Some(keyword) = keyword {
        defaults.push(("data-keywords", Text(keyword)));
    }
    if let Some(shortcut) = nonempty(text(&item["shortcut"])?) {
        defaults.push(("data-shortcut", Text(shortcut)));
    }
    if disabled {
        defaults.push(("aria-disabled", Text("true")));
    }
    secondary(out, tag, attrs.as_ref(), &defaults)?;
    item_icon(out, item)?;
    out.escaped(text(&item["label"])?.unwrap_or_default())?;
    close(out, tag)
}

#[derive(Deserialize, oxblade::Shape)]
struct DropdownMenu {
    id: String,
    trigger: Option<String>,
    items: Option<Vec<Value>>,
    #[serde(default)]
    main_attrs: Attrs,
    #[serde(default)]
    trigger_attrs: Attrs,
    #[serde(default)]
    popover_attrs: Attrs,
    #[serde(default)]
    menu_attrs: Attrs,
}

#[oxblade::component("basecoat::dropdown-menu")]
impl DropdownMenu {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        let id = validate_id(&self.id)?;
        let trigger = format!("{id}-trigger");
        let menu = format!("{id}-menu");
        root(
            out,
            cx,
            "div",
            &self.main_attrs,
            &[("id", Text(id)), ("class", Text("dropdown-menu"))],
        )?;
        secondary(
            out,
            "button",
            Some(&self.trigger_attrs),
            &[
                ("type", Text("button")),
                ("id", Text(&trigger)),
                ("aria-haspopup", Text("menu")),
                ("aria-controls", Text(&menu)),
                ("aria-expanded", Text("false")),
            ],
        )?;
        write_slot_or_prop(out, cx, "trigger", self.trigger.as_deref())?;
        close(out, "button")?;
        secondary(
            out,
            "div",
            Some(&self.popover_attrs),
            &[
                ("id", Text(&format!("{id}-popover"))),
                ("data-popover", Bool(true)),
                ("aria-hidden", Text("true")),
            ],
        )?;
        secondary(
            out,
            "div",
            Some(&self.menu_attrs),
            &[
                ("role", Text("menu")),
                ("id", Text(&menu)),
                ("aria-labelledby", Text(&trigger)),
            ],
        )?;
        menu_content(
            out,
            cx,
            self.items.as_deref(),
            &format!("{id}-items"),
            Tree::Dropdown,
        )?;
        out.raw("</div></div></div>")
    }
}

#[derive(Deserialize, oxblade::Shape)]
struct DropdownItem {
    href: Option<String>,
    #[serde(default)]
    disabled: bool,
}

#[oxblade::component("basecoat::dropdown-menu.item")]
impl DropdownItem {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        let href = self.href.as_deref().map(validate_url).transpose()?;
        let tag = if href.is_some() { "a" } else { "div" };
        root(
            out,
            cx,
            tag,
            &Attrs::new(),
            &[
                ("role", Text("menuitem")),
                ("href", href.into()),
                ("aria-disabled", when(self.disabled, "true")),
            ],
        )?;
        write_slot(out, cx, "slot")?;
        close(out, tag)
    }
}

#[derive(Deserialize, oxblade::Shape)]
struct Tabs {
    id: String,
    tabsets: Option<Vec<Value>>,
    default_tab_index: Option<usize>,
    #[serde(default)]
    main_attrs: Attrs,
    #[serde(default)]
    tablist_attrs: Attrs,
}

#[oxblade::component("basecoat::tabs")]
impl Tabs {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        let id = validate_id(&self.id)?;
        let tabsets = self.tabsets.as_deref().unwrap_or_default();
        limit_items(tabsets.len())?;
        root(
            out,
            cx,
            "div",
            &self.main_attrs,
            &[("class", Text("tabs")), ("id", Text(id))],
        )?;
        if tabsets.is_empty() && cx.slots().text("tablist").is_empty() {
            write_slot(out, cx, "slot")?;
            return close(out, "div");
        }

        secondary(
            out,
            "nav",
            Some(&self.tablist_attrs),
            &[
                ("role", Text("tablist")),
                ("aria-orientation", Text("horizontal")),
            ],
        )?;
        if tabsets.is_empty() {
            write_slot(out, cx, "tablist")?;
        }
        let attrs = tabsets
            .iter()
            .map(|tabset| {
                object(tabset)?;
                item_attrs(&tabset["tab_attrs"])
            })
            .collect::<Result<Vec<_>>>()?;
        let requested = self.default_tab_index.unwrap_or(1);
        let selected = attrs
            .iter()
            .enumerate()
            .filter(|(_, attrs)| !attrs.as_ref().is_some_and(tab_disabled))
            .map(|(index, _)| index + 1)
            .min_by_key(|&index| (index != requested, index));

        for (index, (tabset, attrs)) in tabsets.iter().zip(&attrs).enumerate() {
            let index = index + 1;
            let tab_id = format!("{id}-tab-{index}");
            let panel_id = format!("{id}-panel-{index}");
            let panel = nonempty(text(&tabset["panel"])?).map(|_| panel_id.as_str());
            let active = selected == Some(index);
            secondary(
                out,
                "button",
                attrs.as_ref(),
                &tab_attrs(&tab_id, panel, active, active),
            )?;
            out.escaped(text(&tabset["tab"])?.unwrap_or_default())?;
            close(out, "button")?;
        }
        close(out, "nav")?;

        for (index, tabset) in tabsets.iter().enumerate() {
            if let Some(panel) = nonempty(text(&tabset["panel"])?) {
                let index = index + 1;
                let attrs = item_attrs(&tabset["panel_attrs"])?;
                secondary(
                    out,
                    "div",
                    attrs.as_ref(),
                    &panel_attrs(
                        &format!("{id}-panel-{index}"),
                        &format!("{id}-tab-{index}"),
                        selected != Some(index),
                    ),
                )?;
                out.escaped(panel)?;
                close(out, "div")?;
            }
        }
        if tabsets.is_empty() {
            write_slot(out, cx, "slot")?;
        }
        close(out, "div")
    }
}

fn tab_disabled(attrs: &Attrs) -> bool {
    let mut disabled = false;
    let mut aria_disabled = false;
    for (key, value) in attrs {
        if key.eq_ignore_ascii_case("disabled") {
            disabled = !value.is_null() && value.as_bool() != Some(false);
        } else if key.eq_ignore_ascii_case("aria-disabled") {
            aria_disabled = value.as_bool() == Some(true) || value.as_str() == Some("true");
        }
    }
    disabled || aria_disabled
}

fn tab_attrs<'a>(
    id: &'a str,
    controls: Option<&'a str>,
    selected: bool,
    focusable: bool,
) -> [(&'static str, AttrDefault<'a>); 6] {
    [
        ("type", Text("button")),
        ("role", Text("tab")),
        ("id", Text(id)),
        ("aria-controls", controls.into()),
        ("aria-selected", Bool(selected)),
        ("tabindex", Text(if focusable { "0" } else { "-1" })),
    ]
}

fn panel_attrs<'a>(id: &'a str, labelled_by: &'a str, hidden: bool) -> [(&'static str, AttrDefault<'a>); 5] {
    [
        ("role", Text("tabpanel")),
        ("id", Text(id)),
        ("aria-labelledby", Text(labelled_by)),
        ("tabindex", Text("-1")),
        ("hidden", Bool(hidden)),
    ]
}

#[derive(Deserialize, oxblade::Shape)]
struct Tab {
    id: String,
    controls: Option<String>,
    #[serde(default)]
    selected: bool,
    #[serde(default)]
    disabled: bool,
}

#[oxblade::component("basecoat::tabs.tab")]
impl Tab {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        let id = validate_id(&self.id)?;
        let controls = self.controls.as_deref().map(validate_id).transpose()?;
        let mut defaults = tab_attrs(id, controls, self.selected, self.selected && !self.disabled).to_vec();
        defaults.push(("disabled", Bool(self.disabled)));
        root(out, cx, "button", &Attrs::new(), &defaults)?;
        write_slot(out, cx, "slot")?;
        close(out, "button")
    }
}

#[derive(Deserialize, oxblade::Shape)]
struct TabPanel {
    id: String,
    labelled_by: String,
    #[serde(default)]
    hidden: bool,
}

#[oxblade::component("basecoat::tabs.panel")]
impl TabPanel {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        let id = validate_id(&self.id)?;
        let labelled_by = validate_id(&self.labelled_by)?;
        root(
            out,
            cx,
            "div",
            &Attrs::new(),
            &panel_attrs(id, labelled_by, self.hidden),
        )?;
        write_slot(out, cx, "slot")?;
        close(out, "div")
    }
}

#[derive(Deserialize, oxblade::Shape)]
struct Sidebar {
    id: String,
    label: Option<String>,
    open: Option<bool>,
    side: Option<String>,
    header: Option<String>,
    footer: Option<String>,
    menu: Option<Vec<Value>>,
    breakpoint: Option<u32>,
    initial_open: Option<bool>,
    initial_mobile_open: Option<bool>,
    #[serde(default)]
    main_attrs: Attrs,
    #[serde(default)]
    header_attrs: Attrs,
    #[serde(default)]
    content_attrs: Attrs,
    #[serde(default)]
    footer_attrs: Attrs,
}

#[oxblade::component("basecoat::sidebar")]
impl Sidebar {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        let id = validate_id(&self.id)?;
        let side =
            choice(self.side.as_deref(), &["left", "right"], "invalid sidebar side")?.unwrap_or("left");
        let open = self.open.or(self.initial_open).unwrap_or(true);
        let initial_open = self
            .initial_open
            .or(self.open.filter(|open| !open))
            .map(|open| open.to_string());
        let initial_mobile_open = self.initial_mobile_open.map(|open| open.to_string());
        let breakpoint = self.breakpoint.map(|width| width.to_string());
        root(
            out,
            cx,
            "aside",
            &self.main_attrs,
            &[
                ("id", Text(id)),
                ("class", Text("sidebar")),
                ("data-side", Text(side)),
                ("aria-hidden", Bool(!open)),
                ("inert", Bool(!open)),
                ("data-breakpoint", breakpoint.as_deref().into()),
                ("data-initial-open", initial_open.as_deref().into()),
                ("data-initial-mobile-open", initial_mobile_open.as_deref().into()),
            ],
        )?;
        secondary(
            out,
            "nav",
            None,
            &[(
                "aria-label",
                Text(self.label.as_deref().unwrap_or("Sidebar navigation")),
            )],
        )?;
        for (part, prop, attrs) in [
            ("header", self.header.as_deref(), &self.header_attrs),
            ("section", None, &self.content_attrs),
            ("footer", self.footer.as_deref(), &self.footer_attrs),
        ] {
            if part == "section" {
                secondary(out, part, Some(attrs), &[])?;
                menu_content(
                    out,
                    cx,
                    self.menu.as_deref(),
                    &format!("{id}-content"),
                    Tree::Sidebar,
                )?;
            } else if nonempty(prop).is_some() || !cx.slots().text(part).is_empty() {
                secondary(out, part, Some(attrs), &[])?;
                write_slot_or_prop(out, cx, part, prop)?;
            } else {
                continue;
            }
            close(out, part)?;
        }
        out.raw("</nav></aside>")
    }
}

fn sidebar_group_start(
    out: &mut Output,
    cx: Option<&ComponentContext<'_, '_>>,
    attrs: Option<&Attrs>,
    id: Option<&str>,
    label: Option<&str>,
) -> Result<()> {
    let label = nonempty(label);
    let defaults = [
        ("role", Text("group")),
        (
            "id",
            if label.is_none() && cx.is_some() {
                id.into()
            } else {
                Omit
            },
        ),
        ("aria-labelledby", label.and(id).into()),
    ];
    if let Some(cx) = cx {
        root(out, cx, "div", &Attrs::new(), &defaults)?;
    } else {
        secondary(out, "div", attrs, &defaults)?;
    }
    if let Some(label) = label {
        secondary(out, "h3", None, &[("id", id.into())])?;
        out.escaped(label)?;
        close(out, "h3")?;
    }
    out.raw("<ul>")
}

fn sidebar_submenu_start(out: &mut Output, item: &Value, id: &str) -> Result<()> {
    let id = format!("submenu-{id}");
    let content = format!("{id}-content");
    let attrs = item_attrs(&item["attrs"])?;
    out.raw("<li>")?;
    secondary(
        out,
        "details",
        attrs.as_ref(),
        &[
            ("id", Text(&id)),
            ("open", Bool(item["open"].as_bool().unwrap_or(false))),
        ],
    )?;
    secondary(out, "summary", None, &[("aria-controls", Text(&content))])?;
    item_icon(out, item)?;
    out.raw("<span>")?;
    out.escaped(text(&item["label"])?.unwrap_or_default())?;
    out.raw("</span></summary>")?;
    secondary(out, "ul", None, &[("id", Text(&content))])
}

fn sidebar_tree_item(out: &mut Output, item: &Value) -> Result<()> {
    let href = link(item, "url", "href")?;
    let tag = if href.is_some() { "a" } else { "button" };
    let attrs = item_attrs(&item["attrs"])?;
    out.raw("<li>")?;
    secondary(
        out,
        tag,
        attrs.as_ref(),
        &[
            ("href", href.into()),
            ("type", when(href.is_none(), "button")),
            (
                "aria-current",
                when(item["current"].as_bool().unwrap_or(false), "page"),
            ),
        ],
    )?;
    item_icon(out, item)?;
    out.raw("<span>")?;
    out.escaped(text(&item["label"])?.unwrap_or_default())?;
    close(out, "span")?;
    close(out, tag)?;
    close(out, "li")
}

#[derive(Deserialize, oxblade::Shape)]
struct SidebarGroup {
    id: Option<String>,
    label: Option<String>,
}

#[oxblade::component("basecoat::sidebar.group")]
impl SidebarGroup {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        let id = self.id.as_deref().map(validate_id).transpose()?;
        sidebar_group_start(out, Some(cx), None, id, self.label.as_deref())?;
        write_slot(out, cx, "slot")?;
        out.raw("</ul></div>")
    }
}

#[derive(Deserialize, oxblade::Shape)]
struct SidebarItem {
    href: Option<String>,
    #[serde(default)]
    current: bool,
}

#[oxblade::component("basecoat::sidebar.item")]
impl SidebarItem {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        let href = self.href.as_deref().map(validate_url).transpose()?;
        let tag = if href.is_some() { "a" } else { "button" };
        out.raw("<li>")?;
        root(
            out,
            cx,
            tag,
            &Attrs::new(),
            &[
                ("href", href.into()),
                ("type", when(href.is_none(), "button")),
                ("aria-current", when(self.current, "page")),
            ],
        )?;
        write_slot(out, cx, "icon")?;
        out.raw("<span>")?;
        write_slot(out, cx, "slot")?;
        close(out, "span")?;
        close(out, tag)?;
        close(out, "li")
    }
}

#[derive(Deserialize, oxblade::Shape)]
struct Command {
    id: String,
    items: Option<Vec<Value>>,
    placeholder: Option<String>,
    empty_text: Option<String>,
    #[serde(default)]
    main_attrs: Attrs,
    #[serde(default)]
    input_attrs: Attrs,
    #[serde(default)]
    menu_attrs: Attrs,
}

#[oxblade::component("basecoat::command")]
impl Command {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        let id = validate_id(&self.id)?;
        root(
            out,
            cx,
            "div",
            &self.main_attrs,
            &[
                ("id", Text(id)),
                ("class", Text("command")),
                ("aria-label", Text("Command menu")),
            ],
        )?;
        CommandBody {
            id,
            items: self.items.as_deref(),
            placeholder: self.placeholder.as_deref(),
            empty_text: self.empty_text.as_deref(),
            input_attrs: &self.input_attrs,
            menu_attrs: &self.menu_attrs,
        }
        .render(cx, out)?;
        close(out, "div")
    }
}

#[derive(Deserialize, oxblade::Shape)]
struct CommandDialog {
    id: String,
    items: Option<Vec<Value>>,
    placeholder: Option<String>,
    empty_text: Option<String>,
    #[serde(default)]
    open: bool,
    close_on_overlay_click: Option<bool>,
    #[serde(default)]
    manual_filter: bool,
    #[serde(default)]
    dialog_attrs: Attrs,
    #[serde(default)]
    input_attrs: Attrs,
    #[serde(default)]
    menu_attrs: Attrs,
}

#[oxblade::component("basecoat::command-dialog")]
impl CommandDialog {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        let id = validate_id(&self.id)?;
        root(
            out,
            cx,
            "dialog",
            &self.dialog_attrs,
            &[
                ("id", Text(id)),
                ("class", Text("command-dialog")),
                ("aria-label", Text("Command menu")),
                ("open", Bool(self.open)),
                (
                    "data-bc-backdrop-close",
                    when(self.close_on_overlay_click.unwrap_or(true), "true"),
                ),
            ],
        )?;
        out.raw(if self.manual_filter {
            r#"<div class="command" data-filter="manual">"#
        } else {
            r#"<div class="command">"#
        })?;
        CommandBody {
            id,
            items: self.items.as_deref(),
            placeholder: self.placeholder.as_deref(),
            empty_text: self.empty_text.as_deref(),
            input_attrs: &self.input_attrs,
            menu_attrs: &self.menu_attrs,
        }
        .render(cx, out)?;
        out.raw("</div></dialog>")
    }
}

struct CommandBody<'a> {
    id: &'a str,
    items: Option<&'a [Value]>,
    placeholder: Option<&'a str>,
    empty_text: Option<&'a str>,
    input_attrs: &'a Attrs,
    menu_attrs: &'a Attrs,
}

impl CommandBody<'_> {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        let id = self.id;
        let menu = format!("{id}-menu");
        out.raw("<header>")?;
        out.raw(icons::SEARCH)?;
        secondary(
            out,
            "input",
            Some(self.input_attrs),
            &[
                ("type", Text("text")),
                ("id", Text(&format!("{id}-input"))),
                (
                    "placeholder",
                    Text(self.placeholder.unwrap_or("Type a command or search...")),
                ),
                ("autocomplete", Text("off")),
                ("autocorrect", Text("off")),
                ("spellcheck", Text("false")),
                ("aria-autocomplete", Text("list")),
                ("role", Text("combobox")),
                ("aria-expanded", Text("true")),
                ("aria-controls", Text(&menu)),
            ],
        )?;
        close(out, "header")?;
        secondary(
            out,
            "div",
            Some(self.menu_attrs),
            &[
                ("role", Text("menu")),
                ("id", Text(&menu)),
                ("aria-orientation", Text("vertical")),
                ("data-empty", Text(self.empty_text.unwrap_or("No results found."))),
                ("class", Text("")),
            ],
        )?;
        menu_content(out, cx, self.items, &format!("{id}-items"), Tree::Command)?;
        close(out, "div")
    }
}

#[derive(Deserialize, oxblade::Shape)]
struct Toaster {
    id: Option<String>,
    toasts: Option<Vec<Value>>,
    align: Option<String>,
    #[serde(default)]
    attrs: Attrs,
}

#[oxblade::component("basecoat::toaster")]
impl Toaster {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        let id = validate_id(self.id.as_deref().unwrap_or("toaster"))?;
        let toasts = self.toasts.as_deref().unwrap_or_default();
        limit_items(toasts.len())?;
        let map_align = self
            .attrs
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case("data-align"));
        let align = self
            .align
            .as_deref()
            .or(map_align.map(|(_, value)| text(value)).transpose()?.flatten());
        let align = choice(align, &["start", "center", "end"], "invalid toaster alignment")?;
        // The pinned toast script appends new <li> nodes directly to #toaster.
        // Put its hook on the list so dynamic and server-rendered items share it.
        root(
            out,
            cx,
            "ol",
            &self.attrs,
            &[
                ("id", Text(id)),
                ("class", Text("toaster")),
                ("role", Text("list")),
                ("aria-label", Text("Notifications")),
                ("data-align", align.into()),
            ],
        )?;
        for toast in toasts {
            Toast::deserialize(toast)
                .map_err(render_error)?
                .write(out, None)?;
        }
        write_slot(out, cx, "slot")?;
        close(out, "ol")
    }
}

#[derive(Deserialize, oxblade::Shape)]
struct Toast {
    category: Option<String>,
    title: Option<String>,
    description: Option<String>,
    action: Option<Value>,
    cancel: Option<Value>,
    duration: Option<u64>,
    close_button: Option<bool>,
    #[serde(default)]
    attrs: Attrs,
}

#[oxblade::component("basecoat::toast")]
impl Toast {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        self.write(out, Some(cx))
    }
}

impl Toast {
    fn write(&self, out: &mut Output, cx: Option<&ComponentContext<'_, '_>>) -> Result<()> {
        let category = self.category.as_deref().unwrap_or("success");
        let (role, icon) = match category {
            "success" => ("status", icons::SUCCESS),
            "error" => ("alert", icons::ERROR),
            "info" => ("status", icons::INFO),
            "warning" => ("status", icons::WARNING),
            "loading" => ("status", icons::SPINNER),
            _ => return Err(Error::InvalidConfig("invalid toast category").into()),
        };
        let duration = self.duration.map(|duration| duration.to_string());
        let defaults = [
            ("class", Text("toast")),
            ("data-category", Text(category)),
            ("data-duration", duration.as_deref().into()),
        ];
        if let Some(cx) = cx {
            root(out, cx, "li", &self.attrs, &defaults)?;
        } else {
            secondary(out, "li", Some(&self.attrs), &defaults)?;
        }
        secondary(
            out,
            "div",
            None,
            &[
                ("class", Text("toast-content")),
                ("role", Text(role)),
                ("aria-atomic", Text("true")),
            ],
        )?;
        if !toast_slot(out, cx, "icon")? {
            out.raw(icon)?;
        }
        out.raw("<section>")?;
        for (tag, slot, prop) in [
            ("h2", "title", self.title.as_deref()),
            ("p", "description", self.description.as_deref()),
        ] {
            if nonempty(prop).is_some() || has_slot(cx, slot) {
                secondary(out, tag, None, &[])?;
                if !toast_slot(out, cx, slot)? {
                    out.escaped(prop.unwrap_or_default())?;
                }
                close(out, tag)?;
            }
        }
        toast_slot(out, cx, "slot")?;
        close(out, "section")?;

        let close_button = self.close_button.unwrap_or(true);
        if close_button
            || self.action.is_some()
            || self.cancel.is_some()
            || has_slot(cx, "action")
            || has_slot(cx, "cancel")
        {
            out.raw("<footer>")?;
            for (slot, marker, value) in [
                ("action", "data-toast-action", self.action.as_ref()),
                ("cancel", "data-toast-cancel", self.cancel.as_ref()),
            ] {
                if !toast_slot(out, cx, slot)?
                    && let Some(value) = value
                {
                    toast_button(out, marker, value)?;
                }
            }
            if close_button {
                out.raw(r#"<button type="button" class="btn" data-variant="ghost" data-size="icon-sm" aria-label="Close toast">"#)?;
                out.raw(icons::CLOSE)?;
                close(out, "button")?;
            }
            close(out, "footer")?;
        }
        out.raw("</div></li>")
    }
}

fn has_slot(cx: Option<&ComponentContext<'_, '_>>, slot: &str) -> bool {
    cx.is_some_and(|cx| !cx.slots().text(slot).is_empty())
}

fn toast_slot(out: &mut Output, cx: Option<&ComponentContext<'_, '_>>, slot: &str) -> Result<bool> {
    cx.map_or(Ok(false), |cx| write_slot(out, cx, slot))
}

fn toast_button(out: &mut Output, marker: &'static str, value: &Value) -> Result<()> {
    object(value)?;
    let href = link(value, "href", "url")?;
    let tag = if href.is_some() { "a" } else { "button" };
    // Structured action objects are data only. Do not copy their arbitrary keys or event handlers.
    secondary(
        out,
        tag,
        None,
        &[
            ("href", href.into()),
            ("type", when(href.is_none(), "button")),
            ("class", Text("btn")),
            ("data-variant", Text("outline")),
            ("data-size", Text("sm")),
            (marker, Bool(true)),
        ],
    )?;
    out.escaped(text(&value["label"])?.unwrap_or_default())?;
    close(out, tag)
}
