//! Downstream Blade DataGrid with Vue, Oxwire and HTMX attribute passthrough.

#[path = "support/html.rs"]
mod html;

use html::{Element, Node, parse};
use oxblade::{
    engine::Environment,
    error::ErrorKind,
    loader::MemoryLoader,
    value::{Value, ValueMap},
};
use oxblade_basecoat::register;
use serde_json::json;

const GRID: &str = r#"
<x-basecoat::direction :dir="direction" id="workspace">
  <x-basecoat::sidebar id="crm-sidebar">
    <x-slot:header><strong>Workspace</strong></x-slot:header>
    <x-basecoat::sidebar.group id="crm-pages" label="CRM">
      <x-basecoat::sidebar.item href="/contacts" :current="true">Contacts</x-basecoat::sidebar.item>
    </x-basecoat::sidebar.group>
  </x-basecoat::sidebar>
  <main>
    <h1>Contacts</h1>
    <x-basecoat::table id="contacts-grid" caption="Contact directory">
      <x-slot:toolbar>
        <div id="grid-toolbar">
          <x-basecoat::input id="contact-search" type="search" aria-label="Search contacts" v-model="query" />
          <x-basecoat::sheet id="filters-sheet" trigger="Filters" title="Filter contacts">
            <x-basecoat::checkbox name="active" label="Active contacts only" />
          </x-basecoat::sheet>
          <x-basecoat::popover id="columns-popover" trigger="Columns" side="inline-end">
            <x-basecoat::checkbox name="company" label="Company" :checked="true" />
          </x-basecoat::popover>
        </div>
      </x-slot:toolbar>
      <x-slot:head>
        <x-basecoat::table.row>
          <x-basecoat::table.th id="sort-name" scope="col" ::class="{ sorted: sort === 'name' }" @click="sortBy('name')" v-if="showName" wire:click="sortByName" hx-get="/contacts/sort/name">Contact</x-basecoat::table.th>
          <x-basecoat::table.th>Stage</x-basecoat::table.th>
          <x-basecoat::table.th>Actions</x-basecoat::table.th>
        </x-basecoat::table.row>
      </x-slot:head>
      <x-basecoat::table.body>
        @foreach(row in rows)
          <x-basecoat::table.row>
            <x-basecoat::table.td>
              <x-basecoat::avatar :src="row.avatar" :alt="row.name" />
              {{ row.name }}
            </x-basecoat::table.td>
            <x-basecoat::table.td><x-basecoat::badge>{{ row.stage }}</x-basecoat::badge></x-basecoat::table.td>
            <x-basecoat::table.td>
              <x-basecoat::dropdown-menu id="row-{{ row.id }}" trigger="Actions" :items="row.actions" />
            </x-basecoat::table.td>
          </x-basecoat::table.row>
        @endforeach
      </x-basecoat::table.body>
      <x-slot:pagination><x-basecoat::pagination :current="2" :total="3" base-url="/contacts" /></x-slot:pagination>
    </x-basecoat::table>
    <x-basecoat::button data-bc-dialog-open="global-cmd" size="icon" aria-label="Open commands">
      <x-slot:icon><svg id="trusted-command-icon" aria-hidden="true" viewBox="0 0 16 16"><path d="M2 4h12M2 8h12M2 12h12"/></svg></x-slot:icon>
    </x-basecoat::button>
    <x-basecoat::command-dialog id="global-cmd" :items="commands" :input-attrs="command_attrs" />
  </main>
</x-basecoat::direction>
"#;

fn by_id<'a>(root: &'a Element, id: &str) -> &'a Element {
    let mut matches = root.elements().filter(|el| el.attr("id") == Some(id));
    let element = matches
        .next()
        .unwrap_or_else(|| panic!("no element with id={id:?}"));
    assert!(matches.next().is_none(), "duplicate id={id:?}");
    element
}

#[test]
fn crm_grid_preserves_framework_attributes_and_separates_slots_from_data() {
    const PAYLOAD: &str = "<svg onload=alert(1)>";
    let rows = json!([
        {"id": 1, "name": "Avery Taylor", "stage": "Contacted", "avatar": "/avatars/1.png", "actions": [{"label": PAYLOAD}]},
        {"id": 2, "name": "Morgan Lee", "stage": "Qualified", "avatar": "/avatars/2.png", "actions": [{"label": "Edit contact"}]},
        {"id": 3, "name": "Jordan Park", "stage": "New", "avatar": "/avatars/3.png", "actions": [{"label": "Edit contact"}]},
    ]);
    let commands = json!([{"label":"New contact"}, {"label":"Export contacts"}]);
    let command_attrs = json!({"aria-label":"Search commands"});
    let loader = MemoryLoader::new().view("contacts", GRID);
    let env = register(Environment::builder(loader)).unwrap().build();

    for direction in ["rtl", "ltr"] {
        let markup = env
            .render(
                "contacts",
                ValueMap::from([
                    ("direction".into(), Value::string(direction)),
                    ("rows".into(), Value::Json(&rows)),
                    ("commands".into(), Value::Json(&commands)),
                    ("command_attrs".into(), Value::Json(&command_attrs)),
                ]),
            )
            .unwrap();
        let root = parse(&markup).unwrap();
        let workspace = by_id(&root, "workspace");
        assert_eq!(workspace.attr("dir"), Some(direction));
        assert_eq!(by_id(workspace, "crm-sidebar").tag, "aside");
        let grid = by_id(workspace, "contacts-grid");
        assert_eq!(grid.tag, "table");
        assert_eq!(grid.elements().filter(|el| el.tag == "tr").count(), 4);
        let toolbar = by_id(workspace, "grid-toolbar");
        assert_eq!(by_id(toolbar, "filters-sheet").tag, "dialog");
        assert_eq!(by_id(toolbar, "columns-popover").attr("class"), Some("popover"));
        assert_eq!(by_id(toolbar, "contact-search").attr("v-model"), Some("query"));
        let header = by_id(grid, "sort-name");
        assert_eq!(header.tag, "th");
        for (attr, value) in [
            (":class", "{ sorted: sort === 'name' }"),
            ("@click", "sortBy('name')"),
            ("v-if", "showName"),
            ("wire:click", "sortByName"),
            ("hx-get", "/contacts/sort/name"),
        ] {
            assert_eq!(header.attr(attr), Some(value), "{direction}: {attr}");
        }
        assert_eq!(header.attr("::class"), None);
        for id in 1..=3 {
            let menu = by_id(grid, &format!("row-{id}"));
            assert_eq!(by_id(menu, &format!("row-{id}-menu")).attr("role"), Some("menu"));
        }
        for class in ["badge", "avatar"] {
            assert_eq!(
                grid.elements()
                    .filter(|el| el.attr("class") == Some(class))
                    .count(),
                3
            );
        }
        assert!(
            workspace
                .elements()
                .any(|el| el.tag == "nav" && el.attr("aria-label") == Some("pagination"))
        );
        assert_eq!(
            by_id(workspace, "global-cmd").attr("data-bc-backdrop-close"),
            Some("true")
        );

        let icon = by_id(workspace, "trusted-command-icon");
        assert_eq!(icon.tag, "svg");
        assert_eq!(
            icon.elements().find(|el| el.tag == "path").unwrap().attr("d"),
            Some("M2 4h12M2 8h12M2 12h12")
        );
        assert!(markup.contains(r#"<svg id="trusted-command-icon" aria-hidden="true" viewBox="0 0 16 16">"#));
        let item = by_id(grid, "row-1-items-1");
        assert_eq!(item.children, [Node::Text(PAYLOAD.into())]);
        assert!(markup.contains("&lt;svg onload=alert(1)&gt;"));
        assert!(!markup.contains(PAYLOAD));
        for element in root.elements() {
            for attr in ["onclick", "onpointerdown", "onload"] {
                assert_eq!(element.attr(attr), None, "{direction}: {element:?}");
            }
        }
    }
}

#[test]
fn template_htmx_directives_pass_through_but_data_map_directives_do_not() {
    let env = register(Environment::builder(MemoryLoader::new()))
        .unwrap()
        .build();
    let markup = env
        .render_str(
            r##"<x-basecoat::button data-hx-get="/contacts" hx-target="#rows">Reload</x-basecoat::button>"##,
            Default::default(),
        )
        .unwrap();
    let root = parse(&markup).unwrap();
    let button = root.elements().find(|el| el.tag == "button").unwrap();
    assert_eq!(button.attr("data-hx-get"), Some("/contacts"));
    assert_eq!(button.attr("hx-target"), Some("#rows"));

    for name in ["data-hx-get", "Data-Hx-Post", "data-bc-dialog-open"] {
        let attrs = json!({ (name): "/contacts" });
        let result = env.render_str(
            r#"<x-basecoat::popover id="contacts" :trigger-attrs="attrs" />"#,
            ValueMap::from([("attrs".into(), Value::Json(&attrs))]),
        );
        assert!(
            matches!(result, Err(error) if error.kind == ErrorKind::Render),
            "{name}"
        );
    }
}
