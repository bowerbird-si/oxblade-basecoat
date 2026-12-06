//! Static accessibility audit of the registered components rendered through Blade.

#[path = "support/html.rs"]
mod html;

use std::{collections::BTreeSet, sync::Barrier, thread};

use html::{Element, parse};
use oxblade::{
    engine::Environment,
    loader::MemoryLoader,
    value::{Value, ValueMap},
};
use oxblade_basecoat::{components, register};
use serde_json::json;

const ACTIONS: &str = r#"
<section aria-label="Formatting">
  <x-basecoat::button-group aria-label="Record actions">
    <x-basecoat::button size="icon-lg" aria-label="Add record">
      <x-slot:icon><svg aria-hidden="true"><path d="M2 5h6M5 2v6"/></svg></x-slot:icon>
    </x-basecoat::button>
  </x-basecoat::button-group>
  <x-basecoat::toggle-group aria-label="Text style">
    <x-basecoat::toggle :pressed="true">Bold</x-basecoat::toggle>
  </x-basecoat::toggle-group>
  <x-basecoat::theme-switcher />
</section>
"#;

const FORMS: &str = r#"
<form aria-label="Contact preferences">
  <x-basecoat::field id="email" label="Email" description="Work address" error="Enter a valid address">
    <x-basecoat::input id="email" name="email" type="email" aria-describedby="email-description email-error" />
  </x-basecoat::field>
  <x-basecoat::label for="notes">Notes</x-basecoat::label>
  <x-basecoat::textarea id="notes" name="notes">Follow up next week</x-basecoat::textarea>
  <x-basecoat::checkbox name="updates" label="Receive updates" />
  <x-basecoat::radio-group legend="Preferred contact">
    <x-basecoat::radio name="contact" value="email" label="Email" :checked="true" />
    <x-basecoat::radio name="contact" value="phone" label="Phone" />
  </x-basecoat::radio-group>
  <x-basecoat::switch id="mute" name="mute" label="Mute notifications" :checked="true" />
  <x-basecoat::slider name="volume" min="0" max="100" value="50" aria-label="Volume" />
  <x-basecoat::native-select name="region" aria-label="Region"><option>North</option></x-basecoat::native-select>
  <x-basecoat::input-group>
    <x-slot:start><svg aria-hidden="true"><circle cx="4" cy="4" r="3"/></svg></x-slot:start>
    <x-basecoat::input type="search" aria-label="Search contacts" />
  </x-basecoat::input-group>
  <x-basecoat::input-otp id="verify" name="code" aria-label="Verification code" :separator-after="3" />
  <x-basecoat::select id="stage" name="stage" selected="new">
    <x-basecoat::select.group id="stage-group" label="Available stages">
      <x-basecoat::select.option value="new" :selected="true">New</x-basecoat::select.option>
    </x-basecoat::select.group>
  </x-basecoat::select>
  <x-basecoat::combobox id="owner" name="owner" :clear="true" :input-attrs="owner_attrs">
    <div role="option" data-value="team" aria-selected="false">Team</div>
  </x-basecoat::combobox>
</form>
"#;

const LAYOUT: &str = r#"
<x-basecoat::direction dir="ltr">
  <x-basecoat::card>
    <x-basecoat::card.header title="Activity" />
    <x-basecoat::card.content>
      <x-basecoat::accordion>
        <x-basecoat::accordion.item title="Recent edits" :open="true">Record created</x-basecoat::accordion.item>
      </x-basecoat::accordion>
      <x-basecoat::collapsible title="More information">Archive opens Monday</x-basecoat::collapsible>
      <x-basecoat::separator />
      <x-basecoat::scroll-area label="Recent items">
        <x-basecoat::item title="New contact" description="Added today" />
      </x-basecoat::scroll-area>
      <x-basecoat::aspect-ratio ratio="video"><img src="/placeholder.png" alt="Activity preview"></x-basecoat::aspect-ratio>
    </x-basecoat::card.content>
    <x-basecoat::card.footer>Updated today</x-basecoat::card.footer>
  </x-basecoat::card>
</x-basecoat::direction>
"#;

const NAVIGATION: &str = r#"
<x-basecoat::sidebar id="site-nav">
  <x-basecoat::sidebar.group id="site-pages" label="Pages">
    <x-basecoat::sidebar.item href="/contacts" :current="true">Contacts</x-basecoat::sidebar.item>
  </x-basecoat::sidebar.group>
</x-basecoat::sidebar>
<x-basecoat::breadcrumb :items="breadcrumbs" />
<x-basecoat::tabs id="contact-tabs">
  <x-slot:tablist>
    <x-basecoat::tabs.tab id="notes-tab" controls="notes-panel" :selected="true">Notes</x-basecoat::tabs.tab>
  </x-slot:tablist>
  <x-basecoat::tabs.panel id="notes-panel" labelled-by="notes-tab">Latest notes</x-basecoat::tabs.panel>
</x-basecoat::tabs>
<x-basecoat::tabs id="summary-tabs" :tabsets="tabsets" />
<x-basecoat::dropdown-menu id="record-actions" trigger="Actions">
  <x-basecoat::dropdown-menu.item href="/contacts/edit">Edit contact</x-basecoat::dropdown-menu.item>
</x-basecoat::dropdown-menu>
<x-basecoat::command id="commands" :input-attrs="command_attrs" :items="commands" />
<x-basecoat::command-dialog id="global-commands" :input-attrs="palette_attrs" :items="palette_commands" />
<x-basecoat::pagination :current="2" :total="4" base-url="/contacts" />
"#;

const OVERLAYS: &str = r#"
<x-basecoat::dialog id="edit" trigger="Edit details" title="Edit contact" description="Use a work address">Form</x-basecoat::dialog>
<x-basecoat::alert-dialog id="archive" trigger="Archive" title="Archive contact" description="You can restore this contact later">
  <x-slot:footer><button type="button" data-bc-dialog-close="true">Cancel</button></x-slot:footer>
</x-basecoat::alert-dialog>
<x-basecoat::popover id="columns" trigger="Columns"><p>Visible columns</p></x-basecoat::popover>
<x-basecoat::drawer id="history" trigger="History" title="Contact history"><p>Latest activity</p></x-basecoat::drawer>
<x-basecoat::sheet id="filters" trigger="Filters" title="Contact filters"><p>No filters applied</p></x-basecoat::sheet>
<x-basecoat::tooltip tag="button" type="button" text="Show help">Help</x-basecoat::tooltip>
"#;

const FEEDBACK: &str = r#"
<x-basecoat::alert data-kind="error" variant="destructive" title="Could not save" description="Try again" />
<x-basecoat::alert data-kind="info" title="You are up to date" />
<x-basecoat::badge>New</x-basecoat::badge>
<x-basecoat::toaster>
  <x-basecoat::toast category="success" title="Saved" />
  <x-basecoat::toast category="error" title="Not saved" />
  <x-basecoat::toast category="info" title="Review your changes" />
  <x-basecoat::toast category="warning" title="Edits pending" />
  <x-basecoat::toast category="loading" title="Syncing" />
</x-basecoat::toaster>
<x-basecoat::progress :value="15" :min="10" :max="30" label="Upload" />
<x-basecoat::skeleton class="size-8" />
<x-basecoat::spinner label="Loading contacts" />
<x-basecoat::empty title="No contacts" description="Add a contact to get started">
  <x-slot:actions><a href="/contacts/new">Add contact</a></x-slot:actions>
</x-basecoat::empty>
<x-basecoat::marker variant="separator" label="Today" />
"#;

const DATA: &str = r#"
<x-basecoat::table caption="Contacts">
  <x-basecoat::table.head><x-basecoat::table.row><x-basecoat::table.th>Contact</x-basecoat::table.th></x-basecoat::table.row></x-basecoat::table.head>
  <x-basecoat::table.body><x-basecoat::table.row><x-basecoat::table.td>Sample contact</x-basecoat::table.td></x-basecoat::table.row></x-basecoat::table.body>
  <x-basecoat::table.foot><x-basecoat::table.row><x-basecoat::table.td>1 contact</x-basecoat::table.td></x-basecoat::table.row></x-basecoat::table.foot>
</x-basecoat::table>
<x-basecoat::avatar-group aria-label="Assigned team">
  <x-basecoat::avatar src="/avatars/team.png" alt="Assigned team" fallback="AT" />
</x-basecoat::avatar-group>
<x-basecoat::kbd>Ctrl</x-basecoat::kbd>
<x-basecoat::carousel label="Contact photos" :controls="true"><li>Office</li><li>Reception</li></x-basecoat::carousel>
<x-basecoat::code-block filename="example.txt" code="Contact exported" />
<x-basecoat::chart id="contact-count" label="Monthly contact count">Monthly contact count</x-basecoat::chart>
<x-basecoat::attachment name="Report.pdf" href="/report.pdf" size="2 KB" />
<ol>
  <x-basecoat::message align="end">
    <x-basecoat::bubble align="end">Hello</x-basecoat::bubble>
  </x-basecoat::message>
  <x-basecoat::message>
    <x-basecoat::trace label="Delivery status"><li>Delivered</li></x-basecoat::trace>
  </x-basecoat::message>
</ol>
"#;

fn named(el: &Element) -> bool {
    el.attr("aria-label")
        .is_some_and(|label| !label.trim().is_empty())
}

fn audit(root: &Element, context: &str) -> BTreeSet<String> {
    html::assert_label_targets(root, context);
    let mut ids = BTreeSet::new();
    for element in root.elements() {
        assert!(
            !element.tag.starts_with("x-"),
            "{context}: unrendered component: {element:?}"
        );
        if let Some(id) = element.attr("id") {
            assert!(!id.trim().is_empty(), "{context}: empty id on <{}>", element.tag);
            assert!(ids.insert(id.to_owned()), "{context}: duplicate id {id:?}");
        }
        if element.tag == "svg" {
            let status_spinner = element.attr("role") == Some("status")
                && named(element)
                && element
                    .attr("class")
                    .is_some_and(|c| c.split_ascii_whitespace().any(|c| c == "animate-spin"));
            assert!(
                status_spinner || element.attr("aria-hidden") == Some("true"),
                "{context}: exposed SVG {element:?}"
            );
        }
        if element.tag == "button"
            && matches!(
                element.attr("data-size"),
                Some("icon" | "icon-xs" | "icon-sm" | "icon-lg")
            )
        {
            assert!(named(element), "{context}: unnamed icon button {element:?}");
        }
    }
    for element in root.elements() {
        for name in ["aria-controls", "aria-labelledby", "aria-describedby"] {
            if let Some(value) = element.attr(name) {
                assert!(
                    !value.trim().is_empty(),
                    "{context}: <{}> has empty {name}",
                    element.tag
                );
                for id in value.split_ascii_whitespace() {
                    assert!(
                        ids.contains(id),
                        "{context}: <{}> {name} has no target {id:?}",
                        element.tag
                    );
                }
            }
        }
    }
    ids
}

fn find<'a>(root: &'a Element, name: &str, value: &str) -> &'a Element {
    root.elements()
        .find(|el| el.attr(name) == Some(value))
        .unwrap_or_else(|| panic!("missing {name}={value:?}"))
}

fn role(root: &Element, value: &str) -> bool {
    root.elements().any(|el| el.attr("role") == Some(value))
}

fn expect(element: &Element, tag: &str, attrs: &[(&str, &str)]) {
    assert_eq!(element.tag, tag);
    for &(name, value) in attrs {
        assert_eq!(element.attr(name), Some(value), "{element:?}");
    }
}

#[test]
fn audits_every_registration_and_component_specific_semantics() {
    let templates = [
        ("actions", ACTIONS),
        ("forms", FORMS),
        ("layout", LAYOUT),
        ("navigation", NAVIGATION),
        ("overlays", OVERLAYS),
        ("feedback", FEEDBACK),
        ("data", DATA),
        (
            "assets",
            "<x-basecoat::styles /><x-basecoat::scripts /><x-basecoat::theme-script />",
        ),
    ];
    let covered: BTreeSet<_> = templates
        .iter()
        .flat_map(|(_, template)| {
            template.match_indices("<x-basecoat::").map(|(index, _)| {
                let tail = &template[index + "<x-".len()..];
                tail.split(|c: char| c.is_ascii_whitespace() || c == '>' || c == '/')
                    .next()
                    .unwrap()
            })
        })
        .collect();
    let registrations = components();
    assert_eq!(registrations.len(), 80);
    assert_eq!(
        covered,
        registrations.iter().map(|component| component.name).collect()
    );

    let env = register(Environment::builder(MemoryLoader::new()))
        .unwrap()
        .build();
    let structured = [
        ("owner_attrs", json!({"aria-label": "Owner"})),
        (
            "breadcrumbs",
            json!([{"label": "Home", "href": "/"}, {"label": "Contacts"}]),
        ),
        (
            "tabsets",
            json!([{"tab": "Summary", "panel": "Summary text"}, {"tab": "No panel"}]),
        ),
        ("command_attrs", json!({"aria-label": "Search commands"})),
        ("palette_attrs", json!({"aria-label": "Search all commands"})),
        ("commands", json!([{"label": "Open contacts"}])),
        ("palette_commands", json!([{"label": "Create contact"}])),
    ];
    for (name, template) in templates {
        let data = ValueMap::from_iter(
            structured
                .iter()
                .map(|(key, value)| ((*key).into(), Value::Json(value))),
        );
        let output = env
            .render_str(template, data)
            .unwrap_or_else(|err| panic!("{name}: {err}"));
        let root = parse(&output).unwrap_or_else(|err| panic!("{name}: {err}"));
        assert!(!root.children.is_empty(), "{name}: no output");
        audit(&root, name);
        match name {
            "forms" => {
                // A native checkbox supplies the switch's checked state.
                expect(
                    find(&root, "id", "mute"),
                    "input",
                    &[("role", "switch"), ("type", "checkbox"), ("checked", "checked")],
                );
                let select = find(&root, "id", "stage");
                expect(
                    find(select, "id", "stage-listbox"),
                    "div",
                    &[("role", "listbox"), ("aria-labelledby", "stage-trigger")],
                );
                expect(
                    find(select, "role", "option"),
                    "div",
                    &[("aria-selected", "true")],
                );
                let combo = find(&root, "id", "owner");
                expect(
                    find(combo, "role", "combobox"),
                    "input",
                    &[
                        ("aria-autocomplete", "list"),
                        ("aria-expanded", "false"),
                        ("aria-controls", "owner-listbox"),
                    ],
                );
                assert!(role(combo, "listbox") && role(combo, "option"));
            }
            "navigation" => {
                for (id, tab_id, panel_id) in [
                    ("contact-tabs", "notes-tab", "notes-panel"),
                    ("summary-tabs", "summary-tabs-tab-1", "summary-tabs-panel-1"),
                ] {
                    let tabs = find(&root, "id", id);
                    expect(
                        find(tabs, "role", "tablist"),
                        "nav",
                        &[("aria-orientation", "horizontal")],
                    );
                    expect(
                        find(tabs, "id", tab_id),
                        "button",
                        &[
                            ("role", "tab"),
                            ("aria-selected", "true"),
                            ("aria-controls", panel_id),
                        ],
                    );
                    expect(
                        find(tabs, "id", panel_id),
                        "div",
                        &[("role", "tabpanel"), ("aria-labelledby", tab_id)],
                    );
                }
                let dropdown = find(&root, "id", "record-actions");
                expect(
                    find(dropdown, "role", "menu"),
                    "div",
                    &[("aria-labelledby", "record-actions-trigger")],
                );
                assert!(role(dropdown, "menuitem"));
                for id in ["commands", "global-commands"] {
                    let command = find(&root, "id", id);
                    expect(
                        find(command, "role", "combobox"),
                        "input",
                        &[("aria-autocomplete", "list"), ("aria-expanded", "true")],
                    );
                    assert!(role(command, "menu") && role(command, "menuitem"));
                }
                let pagination = find(&root, "role", "navigation");
                expect(pagination, "nav", &[("aria-label", "pagination")]);
                let breadcrumb = find(&root, "aria-label", "Breadcrumb");
                assert!(
                    breadcrumb
                        .elements()
                        .any(|el| el.attr("aria-current") == Some("page"))
                );
            }
            "overlays" => {
                // <dialog> has an implicit dialog role. The alert variant overrides it.
                let dialog = find(&root, "id", "edit");
                expect(
                    dialog,
                    "dialog",
                    &[
                        ("aria-labelledby", "edit-title"),
                        ("aria-describedby", "edit-description"),
                    ],
                );
                assert!(matches!(dialog.attr("role"), None | Some("dialog")));
                expect(
                    find(&root, "id", "archive"),
                    "dialog",
                    &[
                        ("role", "alertdialog"),
                        ("aria-labelledby", "archive-title"),
                        ("aria-describedby", "archive-description"),
                    ],
                );
            }
            "feedback" => {
                expect(find(&root, "data-kind", "error"), "div", &[("role", "alert")]);
                expect(find(&root, "data-kind", "info"), "div", &[("role", "status")]);
                for category in ["success", "error", "info", "warning", "loading"] {
                    let toast = find(&root, "data-category", category);
                    let expected = if category == "error" { "alert" } else { "status" };
                    expect(find(toast, "role", expected), "div", &[("aria-atomic", "true")]);
                }
                expect(
                    find(&root, "role", "progressbar"),
                    "div",
                    &[
                        ("aria-valuenow", "15"),
                        ("aria-valuemin", "10"),
                        ("aria-valuemax", "30"),
                        ("aria-label", "Upload"),
                    ],
                );
                expect(
                    find(&root, "aria-label", "Loading contacts"),
                    "svg",
                    &[("role", "status")],
                );
            }
            _ => {}
        }
    }
}

const ROW: &str = r#"
<x-basecoat::dropdown-menu id="row-{{ row.id }}" trigger="Actions">
  <x-basecoat::dropdown-menu.item>View {{ row.name }}</x-basecoat::dropdown-menu.item>
</x-basecoat::dropdown-menu>
<x-basecoat::dialog id="record-{{ row.id }}" trigger="Edit" :title="row.name" description="Contact details">
  <p>Update this record.</p>
</x-basecoat::dialog>
"#;

#[test]
fn repeated_includes_and_concurrent_renders_keep_record_ids_local() {
    let loader = MemoryLoader::new()
        .view("page", "@foreach(row in rows)\n@include('record')\n@endforeach")
        .view("record", ROW);
    let env = register(Environment::builder(loader)).unwrap().build();
    let barrier = Barrier::new(4);
    thread::scope(|scope| {
        let workers: Vec<_> = (0..4).map(|worker| {
            let (env, barrier) = (&env, &barrier);
            scope.spawn(move || {
                let rows = json!([{"id": 1, "name": format!("Worker {worker}")}, {"id": 2, "name": "Second"}, {"id": 3, "name": "Third"}]);
                let expected_ids: BTreeSet<_> = (1..=3).flat_map(|id| [
                    format!("row-{id}"), format!("row-{id}-trigger"), format!("row-{id}-menu"),
                    format!("row-{id}-popover"), format!("record-{id}"), format!("record-{id}-title"),
                    format!("record-{id}-description"),
                ]).collect();
                barrier.wait();
                for _ in 0..3 {
                    let output = env.render("page", ValueMap::from([("rows".into(), Value::Json(&rows))])).unwrap();
                    assert!(output.contains(&format!("View Worker {worker}")));
                    let root = parse(&output).unwrap();
                    assert_eq!(audit(&root, "repeated record include"), expected_ids);
                }
            })
        }).collect();
        for worker in workers {
            worker.join().unwrap();
        }
    });
}
