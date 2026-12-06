use std::collections::HashSet;

use indexmap::IndexMap;
use oxblade::{
    attributes::{AttributeBag, AttributeValue},
    encode::e,
    error::Result,
    extend::{ComponentContext, Output},
    render::components::ComponentRegistration,
};
use serde::Serialize;
use serde_json::Value;

use super::{choice, close, open, with_default_slot};
use crate::{
    Error,
    error::render_error,
    html::{
        AttrDefault::{self, Bool, Omit, Text},
        MAX_DEPTH, MAX_ITEMS, merge_attributes, render_component_attrs, render_secondary_attrs, validate_id,
        write_slot, write_slot_or_prop,
    },
    icons,
};

pub(super) const REGISTRATIONS: &[ComponentRegistration] = &[
    Select::OXBLADE_COMPONENT,
    SelectOption::OXBLADE_COMPONENT,
    SelectGroup::OXBLADE_COMPONENT,
    Combobox::OXBLADE_COMPONENT,
    Dialog::OXBLADE_COMPONENT,
    AlertDialog::OXBLADE_COMPONENT,
    Popover::OXBLADE_COMPONENT,
    Drawer::OXBLADE_COMPONENT,
    Sheet::OXBLADE_COMPONENT,
];

type Attrs = IndexMap<String, Value>;
type Defaults<'a> = [(&'a str, AttrDefault<'a>)];
const SIDES: &[&str] = &["bottom", "top", "left", "right"];

fn text_if(flag: bool, value: &str) -> AttrDefault<'_> {
    flag.then_some(value).into()
}

fn present(value: Option<&str>) -> Option<&str> {
    value.filter(|text| !text.is_empty())
}

fn has_content(cx: &ComponentContext<'_, '_>, slot: &str, prop: Option<&str>) -> bool {
    present(prop).is_some() || !cx.slots().text(slot).is_empty()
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

// Reserve relationships and behavior even when their default is omitted.
fn filter_reserved(attrs: &Attrs, reserved: &[&str]) -> Result<Attrs> {
    if attrs.len() > MAX_ITEMS {
        return Err(Error::LimitExceeded("too many secondary attributes").into());
    }
    let mut supplied = Attrs::new();
    for (name, value) in attrs {
        if value.is_array() || value.is_object() {
            return Err(Error::InvalidAttributeValue.into());
        }
        if reserved.iter().any(|key| key.eq_ignore_ascii_case(name)) {
            continue;
        }
        if name.eq_ignore_ascii_case("id") {
            validate_id(value.as_str().ok_or(Error::InvalidId)?)?;
        }
        supplied.insert(name.clone(), value.clone());
    }
    Ok(supplied)
}

fn secondary(
    out: &mut Output,
    name: &str,
    attrs: &Attrs,
    reserved: &[&str],
    defaults: &Defaults<'_>,
) -> Result<()> {
    let attrs = filter_reserved(attrs, reserved)?;
    tag(out, name, &render_component_attrs(&attrs, defaults)?)
}

fn root(
    out: &mut Output,
    cx: &ComponentContext<'_, '_>,
    name: &str,
    attrs: &Attrs,
    reserved: &[&str],
    defaults: &Defaults<'_>,
) -> Result<()> {
    // The typed ID has already been consumed. Do not let a forwarded bag replace it.
    let template = cx.attributes().filter(|_, name| !name.eq_ignore_ascii_case("id"));
    let attrs = filter_reserved(attrs, reserved)?;
    if attrs.is_empty() {
        return tag(out, name, &merge_attributes(&template, defaults)?);
    }

    // Validate the data-driven map independently before combining it with template attributes,
    // which can use a broader set of names. The primary merger expects escaped bag values.
    render_secondary_attrs(&attrs, &[])?;
    let mut mapped = IndexMap::new();
    for (name, value) in attrs {
        let value = match value {
            Value::String(value) => AttributeValue::Text(e(&value)),
            Value::Bool(value) if name.to_ascii_lowercase().starts_with("aria-") => {
                AttributeValue::Text(value.to_string())
            }
            Value::Bool(value) => AttributeValue::Bool(value),
            Value::Number(value) => AttributeValue::Text(value.to_string()),
            _ => AttributeValue::Null,
        };
        mapped.insert(name.to_ascii_lowercase(), value);
    }
    let template = AttributeBag::new(
        template
            .into_iter()
            .map(|(name, value)| (name.to_ascii_lowercase(), value.clone()))
            .collect(),
    );
    let merged = template.merge(&mapped, false).map_err(render_error)?;
    tag(out, name, &merge_attributes(&merged, defaults)?)
}

#[derive(Clone, Copy, Serialize)]
struct Entry<'a> {
    value: &'a str,
    label: &'a str,
}

fn selection(selected: Option<&Value>) -> Result<Vec<Entry<'_>>> {
    let values = match selected {
        None | Some(Value::Null) => &[],
        Some(Value::Array(values)) => values.as_slice(),
        Some(value) => std::slice::from_ref(value),
    };
    if values.len() > MAX_ITEMS {
        return Err(Error::LimitExceeded("too many selected entries").into());
    }
    values
        .iter()
        .map(|entry| {
            if let Some(text) = entry.as_str() {
                return Ok(Entry {
                    value: text,
                    label: text,
                });
            }
            let value = json_text(&entry["value"])?.ok_or(Error::InvalidConfig(
                "selected entries must be strings or objects with a string value",
            ))?;
            let label = json_text(&entry["label"])?.unwrap_or(value);
            Ok(Entry { value, label })
        })
        .collect()
}

fn json_text(value: &Value) -> Result<Option<&str>> {
    match value {
        Value::Null => Ok(None),
        Value::String(text) => Ok(Some(text)),
        _ => Err(Error::InvalidConfig("expected a string in selection data").into()),
    }
}

fn object_format(format: Option<&str>) -> Result<bool> {
    Ok(choice(format, &["value", "object"], "invalid selection format")? == Some("object"))
}

fn hidden_value(
    value_entries: &[Entry<'_>],
    object_entries: &[Entry<'_>],
    multiple: bool,
    object: bool,
) -> Result<String> {
    match (object, multiple) {
        (true, true) => serde_json::to_string(object_entries).map_err(render_error),
        (true, false) => serde_json::to_string(&object_entries.first()).map_err(render_error),
        (false, true) => {
            let values: Vec<_> = value_entries.iter().map(|entry| entry.value).collect();
            serde_json::to_string(&values).map_err(render_error)
        }
        (false, false) => Ok(value_entries.first().map_or("", |entry| entry.value).to_owned()),
    }
}

struct PickerIds {
    trigger: String,
    popover: String,
    listbox: String,
}

impl PickerIds {
    fn new(id: &str) -> Self {
        Self {
            trigger: format!("{id}-trigger"),
            popover: format!("{id}-popover"),
            listbox: format!("{id}-listbox"),
        }
    }

    fn listbox(
        &self,
        out: &mut Output,
        attrs: &Attrs,
        multiple: bool,
        labelled_by: Option<&str>,
    ) -> Result<()> {
        let mut reserved = vec!["id", "role", "aria-orientation", "aria-multiselectable"];
        if labelled_by.is_some() {
            reserved.push("aria-labelledby");
        }
        secondary(
            out,
            "div",
            attrs,
            &reserved,
            &[
                ("role", Text("listbox")),
                ("id", Text(&self.listbox)),
                ("aria-orientation", Text("vertical")),
                ("aria-labelledby", labelled_by.into()),
                ("aria-multiselectable", text_if(multiple, "true")),
            ],
        )
    }
}

fn popover_panel(
    out: &mut Output,
    id: &str,
    attrs: &Attrs,
    side: AttrDefault<'_>,
    align: AttrDefault<'_>,
) -> Result<()> {
    secondary(
        out,
        "div",
        attrs,
        &["id", "data-popover", "aria-hidden"],
        &[
            ("id", Text(id)),
            ("data-popover", Bool(true)),
            ("aria-hidden", Text("true")),
            ("data-side", side),
            ("data-align", align),
        ],
    )
}

fn hidden_input(out: &mut Output, attrs: &Attrs, name: Option<&str>, value: &str) -> Result<()> {
    secondary(
        out,
        "input",
        attrs,
        &["type", "name", "value"],
        &[
            ("type", Text("hidden")),
            ("name", name.into()),
            ("value", Text(value)),
        ],
    )
}

enum Item<'a> {
    Group {
        id: String,
        label: &'a str,
        attrs: Attrs,
        children: Vec<Self>,
    },
    Separator,
    Option {
        id: String,
        value: Option<&'a str>,
        label: &'a str,
        selected: bool,
        disabled: bool,
        attrs: Attrs,
    },
}

#[derive(Default)]
struct ListSelection<'a> {
    first: Option<Entry<'a>>,
    matched: Vec<Entry<'a>>,
}

struct ItemParser<'a> {
    left: usize,
    requested: HashSet<&'a str>,
    selection: ListSelection<'a>,
}

impl<'a> ItemParser<'a> {
    fn parse(&mut self, items: &'a [Value], prefix: &str, depth: usize) -> Result<Vec<Item<'a>>> {
        if depth > MAX_DEPTH {
            return Err(Error::LimitExceeded("select items nested too deeply").into());
        }
        self.left = self
            .left
            .checked_sub(items.len())
            .ok_or(Error::LimitExceeded("too many select items"))?;
        let mut result = Vec::with_capacity(items.len());
        for (index, item) in items.iter().enumerate() {
            if !item.is_object() {
                return Err(Error::InvalidConfig("select items must be objects").into());
            }
            let id = format!("{prefix}-{}", index + 1);
            let kind = json_text(&item["type"])?;
            result.push(match kind {
                Some("separator") => Item::Separator,
                Some("group") => {
                    let group_id = match present(json_text(&item["id"])?) {
                        Some(id) => validate_id(id)?.into(),
                        None => format!("group-label-{id}"),
                    };
                    let children = match &item["items"] {
                        Value::Array(children) if !children.is_empty() => {
                            self.parse(children, &id, depth + 1)?
                        }
                        Value::Array(_) | Value::Null => Vec::new(),
                        _ => return Err(Error::InvalidConfig("select group items must be an array").into()),
                    };
                    Item::Group {
                        id: group_id,
                        label: json_text(&item["label"])?.unwrap_or_default(),
                        attrs: item_attrs(&item["attrs"])?,
                        children,
                    }
                }
                None | Some("item" | "") => {
                    let value = json_text(&item["value"])?;
                    let label = json_text(&item["label"])?.or(value).unwrap_or_default();
                    let entry = Entry {
                        value: value.unwrap_or(label),
                        label,
                    };
                    let attrs = item_attrs(&item["attrs"])?;
                    let disabled = item["disabled"].as_bool().unwrap_or(false)
                        || attrs.iter().any(|(name, value)| {
                            name.eq_ignore_ascii_case("aria-disabled")
                                && (value == true || value.as_str() == Some("true"))
                        });
                    let selected = !disabled && self.requested.contains(entry.value);
                    if !disabled {
                        self.selection.first.get_or_insert(entry);
                        if selected {
                            self.selection.matched.push(entry);
                        }
                    }
                    Item::Option {
                        id,
                        value,
                        label,
                        selected,
                        disabled,
                        attrs,
                    }
                }
                _ => return Err(Error::InvalidConfig("invalid select item type").into()),
            });
        }
        Ok(result)
    }
}

fn item_attrs(value: &Value) -> Result<Attrs> {
    match value {
        Value::Null => Ok(Attrs::new()),
        Value::Object(attrs) if attrs.len() > MAX_ITEMS => {
            Err(Error::LimitExceeded("too many secondary attributes").into())
        }
        Value::Object(attrs) => attrs
            .iter()
            .map(|(name, value)| {
                if value.is_array() || value.is_object() {
                    return Err(Error::InvalidAttributeValue.into());
                }
                Ok((name.clone(), value.clone()))
            })
            .collect(),
        _ => Err(Error::InvalidAttributeValue.into()),
    }
}

fn option_defaults<'a>(
    id: Option<&'a str>,
    value: Option<&'a str>,
    selected: bool,
    disabled: bool,
) -> [(&'static str, AttrDefault<'a>); 5] {
    [
        ("id", id.into()),
        ("role", Text("option")),
        ("data-value", value.into()),
        ("aria-selected", text_if(selected, "true")),
        ("aria-disabled", text_if(disabled, "true")),
    ]
}

impl Item<'_> {
    fn render(&self, out: &mut Output) -> Result<()> {
        match self {
            Self::Separator => out.raw(r#"<hr role="separator">"#),
            Self::Group {
                id,
                label,
                attrs,
                children,
            } => {
                secondary(
                    out,
                    "div",
                    attrs,
                    &["role", "aria-labelledby"],
                    &[("role", Text("group")), ("aria-labelledby", Text(id))],
                )?;
                heading(out, Some(id), label)?;
                for child in children {
                    child.render(out)?;
                }
                close(out, "div")
            }
            Self::Option {
                id,
                value,
                label,
                selected,
                disabled,
                attrs,
            } => {
                secondary(
                    out,
                    "div",
                    attrs,
                    &["id", "role", "data-value", "aria-selected", "aria-disabled"],
                    &option_defaults(Some(id), *value, *selected, *disabled),
                )?;
                out.escaped(label)?;
                close(out, "div")
            }
        }
    }
}

fn heading(out: &mut Output, id: Option<&str>, label: &str) -> Result<()> {
    out.raw(r#"<div role="heading""#)?;
    if let Some(id) = id {
        out.raw(r#" id=""#)?;
        out.escaped(id)?;
        out.raw("\"")?;
    }
    out.raw(">")?;
    out.escaped(label)?;
    close(out, "div")
}

#[derive(serde::Deserialize, oxblade::Shape)]
struct Select {
    id: String,
    selected: Option<Value>,
    name: Option<String>,
    items: Option<Vec<Value>>,
    #[serde(default)]
    multiple: bool,
    placeholder: Option<String>,
    #[serde(default)]
    close_on_select: bool,
    format: Option<String>,
    #[serde(default)]
    main_attrs: Attrs,
    #[serde(default)]
    trigger_attrs: Attrs,
    #[serde(default)]
    popover_attrs: Attrs,
    #[serde(default)]
    listbox_attrs: Attrs,
    #[serde(default)]
    input_attrs: Attrs,
}

#[oxblade::component("basecoat::select")]
impl Select {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        let id = validate_id(&self.id)?;
        let ids = PickerIds::new(id);
        let object = object_format(self.format.as_deref())?;
        let selected = selection(self.selected.as_ref())?;
        let placeholder = present(self.placeholder.as_deref());
        let mut parser = ItemParser {
            left: MAX_ITEMS,
            requested: selected.iter().map(|entry| entry.value).collect(),
            selection: ListSelection::default(),
        };
        let items = parser.parse(
            self.items.as_deref().unwrap_or_default(),
            &format!("{id}-items"),
            1,
        )?;
        let ListSelection { first, matched } = parser.selection;
        let matched = if items.is_empty() { &selected } else { &matched };
        let fallback = if placeholder.is_none() { first } else { None };
        let default = matched.first().copied().or(fallback);
        let entries = if self.multiple && !matched.is_empty() {
            matched.as_slice()
        } else {
            default.as_slice()
        };

        root(
            out,
            cx,
            "div",
            &self.main_attrs,
            &["id", "data-format", "data-close-on-select"],
            &[
                ("id", Text(id)),
                ("class", Text("select")),
                ("data-format", text_if(object, "object")),
                ("data-placeholder", placeholder.into()),
                (
                    "data-close-on-select",
                    text_if(self.multiple && self.close_on_select, "true"),
                ),
            ],
        )?;
        secondary(
            out,
            "button",
            &self.trigger_attrs,
            &["id", "aria-haspopup", "aria-expanded", "aria-controls", "type"],
            &[
                ("type", Text("button")),
                ("class", Text("btn-outline btn")),
                ("id", Text(&ids.trigger)),
                ("aria-haspopup", Text("listbox")),
                ("aria-expanded", Text("false")),
                ("aria-controls", Text(&ids.listbox)),
                ("data-variant", Text("outline")),
            ],
        )?;
        out.raw(r#"<span class="truncate">"#)?;
        if entries.is_empty() {
            out.escaped(placeholder.unwrap_or_default())?;
        } else {
            for (index, entry) in entries.iter().enumerate() {
                if index > 0 {
                    out.raw(", ")?;
                }
                out.escaped(entry.label)?;
            }
        }
        close(out, "span")?;
        styled_icon(
            out,
            icons::CHEVRON_DOWN,
            "text-muted-foreground opacity-50 shrink-0",
        )?;
        close(out, "button")?;
        popover_panel(out, &ids.popover, &self.popover_attrs, Omit, Omit)?;
        ids.listbox(out, &self.listbox_attrs, self.multiple, Some(&ids.trigger))?;
        if items.is_empty() {
            write_slot(out, cx, "slot")?;
        } else {
            for item in &items {
                item.render(out)?;
            }
        }
        out.raw("</div></div>")?;

        let name = format!("{id}-value");
        let value_entries = if self.multiple {
            selected.as_slice()
        } else {
            entries
        };
        let value = hidden_value(value_entries, entries, self.multiple, object)?;
        hidden_input(
            out,
            &self.input_attrs,
            Some(present(self.name.as_deref()).unwrap_or(&name)),
            &value,
        )?;
        close(out, "div")
    }
}

#[derive(serde::Deserialize, oxblade::Shape)]
struct SelectOption {
    value: String,
    #[serde(default)]
    selected: bool,
    #[serde(default)]
    disabled: bool,
}

#[oxblade::component("basecoat::select.option")]
impl SelectOption {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        with_default_slot(
            out,
            cx,
            "div",
            &option_defaults(None, Some(&self.value), self.selected, self.disabled),
        )
    }
}

#[derive(serde::Deserialize, oxblade::Shape)]
struct SelectGroup {
    id: Option<String>,
    label: Option<String>,
}

#[oxblade::component("basecoat::select.group")]
impl SelectGroup {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        let id = self.id.as_deref().map(validate_id).transpose()?;
        let label = present(self.label.as_deref());
        open(
            out,
            cx,
            "div",
            &[
                ("role", Text("group")),
                ("id", if label.is_none() { id.into() } else { Omit }),
                ("aria-labelledby", label.and(id).into()),
            ],
        )?;
        if let Some(label) = label {
            heading(out, id, label)?;
        }
        write_slot(out, cx, "slot")?;
        close(out, "div")
    }
}

fn styled_icon(out: &mut Output, icon: &str, class: &str) -> Result<()> {
    // All callers pass package-owned icons and class literals.
    out.raw("<svg class=\"")?;
    out.raw(class)?;
    out.raw("\"")?;
    out.raw(icon.strip_prefix("<svg").unwrap_or(icon))
}

#[derive(serde::Deserialize, oxblade::Shape)]
struct Combobox {
    id: String,
    selected: Option<Value>,
    name: Option<String>,
    #[serde(default)]
    multiple: bool,
    placeholder: Option<String>,
    #[serde(default)]
    close_on_select: bool,
    #[serde(default)]
    clear: bool,
    #[serde(default)]
    auto_highlight: bool,
    format: Option<String>,
    #[serde(default)]
    main_attrs: Attrs,
    #[serde(default)]
    input_attrs: Attrs,
    #[serde(default)]
    popover_attrs: Attrs,
    #[serde(default)]
    listbox_attrs: Attrs,
    #[serde(default)]
    hidden_input_attrs: Attrs,
}

#[oxblade::component("basecoat::combobox")]
impl Combobox {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        let id = validate_id(&self.id)?;
        let ids = PickerIds::new(id);
        let object = object_format(self.format.as_deref())?;
        let selected = selection(self.selected.as_ref())?;
        let value = hidden_value(&selected, &selected, self.multiple, object)?;
        root(
            out,
            cx,
            "div",
            &self.main_attrs,
            &["id", "data-format", "data-close-on-select", "data-auto-highlight"],
            &[
                ("id", Text(id)),
                ("class", Text("combobox")),
                ("data-format", text_if(object, "object")),
                (
                    "data-close-on-select",
                    text_if(self.multiple && self.close_on_select, "true"),
                ),
                ("data-auto-highlight", text_if(self.auto_highlight, "true")),
            ],
        )?;
        self.visible_input(out, &ids.listbox)?;
        popover_panel(out, &ids.popover, &self.popover_attrs, Omit, Omit)?;
        ids.listbox(out, &self.listbox_attrs, self.multiple, None)?;
        write_slot(out, cx, "slot")?;
        out.raw("</div></div>")?;
        hidden_input(
            out,
            &self.hidden_input_attrs,
            present(self.name.as_deref()),
            &value,
        )?;
        close(out, "div")
    }
}

impl Combobox {
    fn visible_input(&self, out: &mut Output, listbox: &str) -> Result<()> {
        let clear = self.clear && !self.multiple;
        let mut attrs = self.input_attrs.clone();
        if clear {
            let mut wrapper = Attrs::new();
            attrs.retain(|name, value| {
                if name.eq_ignore_ascii_case("class") {
                    wrapper.insert(name.clone(), value.clone());
                    false
                } else {
                    true
                }
            });
            secondary(out, "div", &wrapper, &[], &[("class", Text("input-group"))])?;
        }
        // In multiple mode Basecoat wraps the input and populates the chips at initialization.
        secondary(
            out,
            "input",
            &attrs,
            &[
                "type",
                "role",
                "aria-autocomplete",
                "aria-expanded",
                "aria-controls",
            ],
            &[
                ("type", Text("text")),
                ("role", Text("combobox")),
                (
                    "placeholder",
                    Text(self.placeholder.as_deref().unwrap_or_default()),
                ),
                ("autocomplete", Text("off")),
                ("autocorrect", Text("off")),
                ("spellcheck", Text("false")),
                ("aria-autocomplete", Text("list")),
                ("aria-expanded", Text("false")),
                ("aria-controls", Text(listbox)),
            ],
        )?;
        if clear {
            out.raw(r#"<span role="group" data-align="inline-end"><button type="button" data-clear aria-label="Clear selection">"#)?;
            styled_icon(out, icons::CLOSE, "size-4")?;
            close(out, "button")?;
            secondary(
                out,
                "button",
                &Attrs::new(),
                &[],
                &[
                    ("type", Text("button")),
                    ("class", Text("btn")),
                    ("data-variant", Text("ghost")),
                    ("data-size", Text("icon-xs")),
                    ("aria-label", Text("Open suggestions")),
                    ("aria-haspopup", Text("listbox")),
                    ("aria-expanded", Text("false")),
                    ("aria-controls", Text(listbox)),
                ],
            )?;
            out.raw(icons::CHEVRON_DOWN)?;
            out.raw("</button></span></div>")?;
        } else if !self.multiple {
            styled_icon(out, icons::CHEVRON_DOWN, "combobox-trigger-icon")?;
        }
        Ok(())
    }
}

#[derive(serde::Deserialize, oxblade::Shape)]
struct Popover {
    id: String,
    trigger: Option<String>,
    side: Option<String>,
    align: Option<String>,
    #[serde(default)]
    main_attrs: Attrs,
    #[serde(default)]
    trigger_attrs: Attrs,
    #[serde(default)]
    popover_attrs: Attrs,
}

#[oxblade::component("basecoat::popover")]
impl Popover {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        let id = validate_id(&self.id)?;
        let trigger = format!("{id}-trigger");
        let panel = format!("{id}-popover");
        let side = choice(
            self.side.as_deref(),
            &["bottom", "top", "left", "right", "inline-start", "inline-end"],
            "invalid popover side",
        )?;
        let align = choice(
            self.align.as_deref(),
            &["start", "center", "end"],
            "invalid popover alignment",
        )?;
        root(
            out,
            cx,
            "div",
            &self.main_attrs,
            &["id"],
            &[("id", Text(id)), ("class", Text("popover"))],
        )?;
        secondary(
            out,
            "button",
            &self.trigger_attrs,
            &["id", "type", "aria-expanded", "aria-controls"],
            &[
                ("id", Text(&trigger)),
                ("type", Text("button")),
                ("aria-expanded", Text("false")),
                ("aria-controls", Text(&panel)),
            ],
        )?;
        write_slot_or_prop(out, cx, "trigger", self.trigger.as_deref())?;
        close(out, "button")?;
        popover_panel(out, &panel, &self.popover_attrs, side.into(), align.into())?;
        write_slot(out, cx, "slot")?;
        out.raw("</div></div>")
    }
}

#[derive(Clone, Copy)]
enum DialogKind {
    Dialog,
    Alert,
    Drawer,
    Sheet,
}

impl DialogKind {
    fn sliding(self) -> bool {
        matches!(self, Self::Drawer | Self::Sheet)
    }
}

struct DialogParts<'a> {
    id: &'a str,
    trigger: Option<&'a str>,
    title: Option<&'a str>,
    description: Option<&'a str>,
    footer: Option<&'a str>,
    side: Option<&'a str>,
    open: bool,
    close_button: bool,
    backdrop: bool,
    dialog_attrs: &'a Attrs,
    trigger_attrs: &'a Attrs,
    header_attrs: &'a Attrs,
    body_attrs: &'a Attrs,
    footer_attrs: &'a Attrs,
}

const DIALOG_TRIGGER_RESERVED: &[&str] = &["type", "data-bc-dialog-open"];

impl DialogParts<'_> {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output, kind: DialogKind) -> Result<()> {
        let id = validate_id(self.id)?;
        let title = has_content(cx, "title", self.title).then(|| format!("{id}-title"));
        let description =
            has_content(cx, "description", self.description).then(|| format!("{id}-description"));
        let side = choice(self.side, SIDES, "invalid drawer or sheet side")?;
        let class = match kind {
            DialogKind::Drawer => "drawer",
            DialogKind::Sheet => "sheet",
            DialogKind::Dialog | DialogKind::Alert => "dialog",
        };
        let side = if matches!(kind, DialogKind::Sheet) {
            side.or(Some("right"))
        } else {
            side
        };
        if has_content(cx, "trigger", self.trigger) {
            secondary(
                out,
                "button",
                self.trigger_attrs,
                DIALOG_TRIGGER_RESERVED,
                &[("type", Text("button")), ("data-bc-dialog-open", Text(id))],
            )?;
            write_slot_or_prop(out, cx, "trigger", self.trigger)?;
            close(out, "button")?;
        } else {
            render_secondary_attrs(
                &filter_reserved(self.trigger_attrs, DIALOG_TRIGGER_RESERVED)?,
                &[],
            )?;
        }

        root(
            out,
            cx,
            "dialog",
            self.dialog_attrs,
            &[
                "id",
                "role",
                "aria-labelledby",
                "aria-describedby",
                "open",
                "data-bc-backdrop-close",
                "data-drawer-initialized",
            ],
            &[
                ("id", Text(id)),
                ("class", Text(class)),
                ("role", text_if(matches!(kind, DialogKind::Alert), "alertdialog")),
                ("data-side", side.into()),
                ("aria-labelledby", title.as_deref().into()),
                ("aria-describedby", description.as_deref().into()),
                ("open", Bool(self.open)),
                ("data-bc-backdrop-close", text_if(self.backdrop, "true")),
                // Basecoat 1.3.0's drawer initializer always adds a backdrop listener.
                // Opt out of that initializer (and its exit animation) when closing is disabled.
                (
                    "data-drawer-initialized",
                    text_if(kind.sliding() && !self.backdrop, "true"),
                ),
            ],
        )?;
        let surface = if kind.sliding() { "article" } else { "div" };
        tag(out, surface, "")?;
        self.header(cx, out, title.as_deref(), description.as_deref())?;
        slot_section(cx, out, "section", "slot", None, self.body_attrs)?;
        slot_section(cx, out, "footer", "footer", self.footer, self.footer_attrs)?;
        if self.close_button {
            let label = if matches!(kind, DialogKind::Sheet) {
                "Close sheet"
            } else {
                "Close dialog"
            };
            secondary(
                out,
                "button",
                &Attrs::new(),
                &[],
                &[
                    ("type", Text("button")),
                    ("class", Text("btn")),
                    ("data-variant", Text("ghost")),
                    ("data-size", Text("icon-sm")),
                    ("aria-label", Text(label)),
                    ("data-bc-dialog-close", Text("true")),
                ],
            )?;
            out.raw(icons::CLOSE)?;
            close(out, "button")?;
        }
        close(out, surface)?;
        close(out, "dialog")
    }

    fn header(
        &self,
        cx: &ComponentContext<'_, '_>,
        out: &mut Output,
        title: Option<&str>,
        description: Option<&str>,
    ) -> Result<()> {
        if title.is_none() && description.is_none() && !has_content(cx, "header", None) {
            render_secondary_attrs(&filter_reserved(self.header_attrs, &["id"])?, &[])?;
            return Ok(());
        }
        secondary(out, "header", self.header_attrs, &["id"], &[])?;
        write_slot(out, cx, "header")?;
        for (id, tag, slot, prop) in [
            (title, "h2", "title", self.title),
            (description, "p", "description", self.description),
        ] {
            if let Some(id) = id {
                secondary(out, tag, &Attrs::new(), &[], &[("id", Text(id))])?;
                write_slot_or_prop(out, cx, slot, prop)?;
                close(out, tag)?;
            }
        }
        close(out, "header")
    }
}

fn slot_section(
    cx: &ComponentContext<'_, '_>,
    out: &mut Output,
    name: &str,
    slot: &str,
    prop: Option<&str>,
    attrs: &Attrs,
) -> Result<()> {
    if has_content(cx, slot, prop) {
        secondary(out, name, attrs, &[], &[])?;
        write_slot_or_prop(out, cx, slot, prop)?;
        close(out, name)?;
    } else {
        render_secondary_attrs(attrs, &[])?;
    }
    Ok(())
}

fn yes() -> bool {
    true
}

#[derive(serde::Deserialize, oxblade::Shape)]
struct Dialog {
    id: String,
    trigger: Option<String>,
    title: Option<String>,
    description: Option<String>,
    footer: Option<String>,
    #[serde(default)]
    open: bool,
    #[serde(default = "yes")]
    close_button: bool,
    #[serde(default = "yes")]
    close_on_overlay_click: bool,
    #[serde(default)]
    dialog_attrs: Attrs,
    #[serde(default)]
    trigger_attrs: Attrs,
    #[serde(default)]
    header_attrs: Attrs,
    #[serde(default)]
    body_attrs: Attrs,
    #[serde(default)]
    footer_attrs: Attrs,
}

#[oxblade::component("basecoat::dialog")]
impl Dialog {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        DialogParts {
            id: &self.id,
            trigger: self.trigger.as_deref(),
            title: self.title.as_deref(),
            description: self.description.as_deref(),
            footer: self.footer.as_deref(),
            side: None,
            open: self.open,
            close_button: self.close_button,
            backdrop: self.close_on_overlay_click,
            dialog_attrs: &self.dialog_attrs,
            trigger_attrs: &self.trigger_attrs,
            header_attrs: &self.header_attrs,
            body_attrs: &self.body_attrs,
            footer_attrs: &self.footer_attrs,
        }
        .render(cx, out, DialogKind::Dialog)
    }
}

#[derive(serde::Deserialize, oxblade::Shape)]
struct AlertDialog {
    id: String,
    trigger: Option<String>,
    title: Option<String>,
    description: Option<String>,
    #[serde(default)]
    open: bool,
    #[serde(default)]
    dialog_attrs: Attrs,
    #[serde(default)]
    trigger_attrs: Attrs,
    #[serde(default)]
    header_attrs: Attrs,
    #[serde(default)]
    footer_attrs: Attrs,
}

#[oxblade::component("basecoat::alert-dialog")]
impl AlertDialog {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        DialogParts {
            id: &self.id,
            trigger: self.trigger.as_deref(),
            title: self.title.as_deref(),
            description: self.description.as_deref(),
            footer: None,
            side: None,
            open: self.open,
            close_button: false,
            backdrop: false,
            dialog_attrs: &self.dialog_attrs,
            trigger_attrs: &self.trigger_attrs,
            header_attrs: &self.header_attrs,
            body_attrs: &Attrs::new(),
            footer_attrs: &self.footer_attrs,
        }
        .render(cx, out, DialogKind::Alert)
    }
}

macro_rules! sliding_dialog {
    ($component:ident, $name:literal, $($close:ident)?) => {
        #[derive(serde::Deserialize, oxblade::Shape)]
        struct $component {
            id: String,
            trigger: Option<String>,
            title: Option<String>,
            description: Option<String>,
            side: Option<String>,
            #[serde(default)]
            open: bool,
            $(
                #[serde(default = "yes")]
                $close: bool,
            )?
            #[serde(default = "yes")]
            close_on_overlay_click: bool,
            #[serde(default)]
            dialog_attrs: Attrs,
            #[serde(default)]
            trigger_attrs: Attrs,
        }

        #[oxblade::component($name)]
        impl $component {
            fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
                let close_button = sliding_dialog!(@close self $($close)?);
                let attrs = Attrs::new();
                DialogParts {
                    id: &self.id,
                    trigger: self.trigger.as_deref(),
                    title: self.title.as_deref(),
                    description: self.description.as_deref(),
                    footer: None,
                    side: self.side.as_deref(),
                    open: self.open,
                    close_button,
                    backdrop: self.close_on_overlay_click,
                    dialog_attrs: &self.dialog_attrs,
                    trigger_attrs: &self.trigger_attrs,
                    header_attrs: &attrs,
                    body_attrs: &attrs,
                    footer_attrs: &attrs,
                }
                .render(cx, out, DialogKind::$component)
            }
        }
    };
    (@close $this:ident $close:ident) => { $this.$close };
    (@close $this:ident) => { false };
}

sliding_dialog!(Drawer, "basecoat::drawer",);
sliding_dialog!(Sheet, "basecoat::sheet", close_button);
