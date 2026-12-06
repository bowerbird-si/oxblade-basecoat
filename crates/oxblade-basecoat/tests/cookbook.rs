//! Compile and render the published documentation templates through oxblade.

#![allow(clippy::expect_used)]

#[path = "support/html.rs"]
mod html;

use html::{Element, Node};
use oxblade::{
    engine::Environment,
    error::Result,
    loader::MemoryLoader,
    value::{Value, ValueMap},
};
use oxblade_basecoat::Options;
use serde_json::json;

const COOKBOOK: &str = include_str!("../../../docs/cookbook.md");
const FORMS: &str = include_str!("../../../docs/forms.md");
const HOME: &str = include_str!("../../../docs/home.toml");
const GETTING_STARTED: &str = include_str!("../../../docs/getting-started.md");

fn between<'a>(source: &'a str, open: &str, close: &str) -> &'a str {
    let (_, tail) = source.split_once(open).expect("documented snippet opening");
    let (snippet, _) = tail.split_once(close).expect("documented snippet closing");
    snippet
}

fn recipe(section: &str) -> &str {
    let (_, tail) = COOKBOOK.split_once(section).expect("cookbook section");
    let section = tail.split("\n## ").next().expect("cookbook section body");
    between(section, "```blade\n", "```")
}

fn blade() -> Result<Environment<MemoryLoader>> {
    Ok(oxblade_basecoat::register(Environment::builder(MemoryLoader::new()))?.build())
}

fn assert_markup(markup: &str) -> Element {
    let root = html::parse(markup).expect("well-formed output fragment");
    for element in root.elements() {
        assert_eq!(element.attr("onclick"), None, "{element:?}");
        assert!(
            !element.tag.starts_with("x-"),
            "unrendered component: {element:?}"
        );
    }
    html::assert_label_targets(&root, "published example");
    root
}

fn assert_label(root: &Element, id: &str, tag: &str) {
    assert!(
        root.elements()
            .any(|el| el.tag == "label" && el.attr("for") == Some(id)),
        "missing label for={id:?}"
    );
    assert_eq!(by_id(root, id).tag, tag);
}

fn by_id<'a>(root: &'a Element, id: &str) -> &'a Element {
    let mut matching = root.elements().filter(|el| el.attr("id") == Some(id));
    let element = matching.next().unwrap_or_else(|| panic!("missing id={id:?}"));
    assert!(matching.next().is_none(), "duplicate id={id:?}");
    element
}

#[test]
fn settings_form_with_and_without_validation_errors() -> Result<()> {
    let env = blade()?;
    let template = recipe("## Settings form with validation errors\n");
    let workspace = json!({"name": "Example Studio", "default_role": "editor", "weekly_digest": true});
    let roles = json!([{"value": "viewer", "label": "Viewer"}, {"value": "editor", "label": "Editor"}]);

    for error in [Some("Choose a different workspace name."), None] {
        let markup = env.render_str(
            template,
            ValueMap::from([
                ("workspace".into(), Value::Json(&workspace)),
                ("roles".into(), Value::Json(&roles)),
                ("name_error".into(), error.map_or(Value::Null, Value::string)),
            ]),
        )?;
        let root = assert_markup(&markup);
        assert_label(&root, "workspace-name", "input");
        assert_label(&root, "default-role-trigger", "button");
        let input = by_id(&root, "workspace-name");
        assert_eq!(input.attr("value"), Some("Example Studio"));
        assert_eq!(input.attr("aria-invalid"), error.map(|_| "true"));
        assert_eq!(
            input.attr("aria-describedby"),
            Some(if error.is_some() {
                "workspace-name-description workspace-name-error"
            } else {
                "workspace-name-description"
            })
        );
        by_id(&root, "workspace-name-description");

        let alert = root
            .elements()
            .find(|el| el.tag == "div" && el.attr("class") == Some("alert alert-destructive"));
        if let Some(message) = error {
            assert_eq!(alert.and_then(|el| el.attr("role")), Some("alert"));
            assert!(markup.contains("Fix the highlighted fields"));
            let field_error = by_id(&root, "workspace-name-error");
            assert_eq!(field_error.attr("role"), Some("alert"));
            assert_eq!(field_error.children, [Node::Text(message.into())]);
        } else {
            assert!(alert.is_none());
            assert!(
                root.elements()
                    .all(|el| el.attr("id") != Some("workspace-name-error"))
            );
        }

        let select = by_id(&root, "default-role");
        assert_eq!(select.tag, "div");
        assert_eq!(select.attr("class"), Some("select"));
        assert!(
            select
                .elements()
                .any(|el| el.attr("name") == Some("default_role") && el.attr("value") == Some("editor"))
        );
        assert!(root.elements().any(|el| el.tag == "input"
            && el.attr("type") == Some("checkbox")
            && el.attr("role") == Some("switch")
            && el.attr("checked").is_some()));
        assert!(
            root.elements()
                .any(|el| el.tag == "button" && el.attr("data-bc-dialog-open") == Some("delete-workspace"))
        );
        let dialog = by_id(&root, "delete-workspace");
        assert_eq!(dialog.tag, "dialog");
        assert_eq!(dialog.attr("class"), Some("dialog"));
        assert_eq!(dialog.attr("role"), Some("alertdialog"));
    }
    Ok(())
}

#[test]
fn contacts_table_renders_distinct_actions_and_pagination() -> Result<()> {
    let contacts = json!([
        {"id": 1, "name": "Jane Van Placeholder", "email": "jane@example.test", "status": "Active", "initials": "JP"},
        {"id": 2, "name": "Alex Example", "email": "alex@example.test", "status": "Archived", "initials": "AE"},
    ]);
    let row_actions = json!([{"label": "View contact", "href": "/contacts"}]);
    let markup = blade()?.render_str(
        recipe("## Data table with filter sheet and column popover\n"),
        ValueMap::from([
            ("contacts".into(), Value::Json(&contacts)),
            ("page".into(), Value::Int(2)),
            ("last_page".into(), Value::Int(3)),
            ("row_actions".into(), Value::Json(&row_actions)),
        ]),
    )?;
    let root = assert_markup(&markup);
    let table = root
        .elements()
        .find(|el| el.tag == "table" && el.attr("class") == Some("table"))
        .expect("contacts table");
    assert_eq!(table.elements().filter(|el| el.tag == "tr").count(), 3);
    for (id, name) in [(1, "Jane Van Placeholder"), (2, "Alex Example")] {
        let menu = by_id(table, &format!("contact-actions-{id}"));
        assert!(
            menu.elements()
                .any(|el| el.children == [Node::Text("View contact".into())])
        );
        assert!(markup.contains(name));
    }
    let sheet = by_id(&root, "contacts-filters");
    assert_eq!(sheet.tag, "dialog");
    let form = by_id(sheet, "contacts-filter-form");
    assert_eq!(form.tag, "form");
    assert_eq!(form.attr("method"), Some("GET"));
    assert_label(form, "filter-status", "select");
    assert!(sheet.elements().any(|el| el.tag == "button"
        && el.attr("type") == Some("submit")
        && el.attr("form") == Some("contacts-filter-form")
        && el.children == [Node::Text("Apply filters".into())]));

    let popover = by_id(&root, "contacts-columns");
    assert_eq!(popover.tag, "div");
    assert_eq!(popover.attr("class"), Some("popover"));
    let pagination = root
        .elements()
        .find(|el| {
            el.tag == "nav"
                && el.attr("role") == Some("navigation")
                && el.attr("aria-label") == Some("pagination")
        })
        .expect("pagination navigation");
    assert!(
        pagination
            .elements()
            .any(|el| el.attr("href") == Some("/contacts?page=2") && el.attr("aria-current") == Some("page"))
    );
    Ok(())
}

#[test]
fn command_palette_renders_shortcut_and_escapes_toast_text() -> Result<()> {
    let commands = json!([{"label": "Open settings", "keywords": "preferences", "href": "/settings"}]);
    let toasts = json!([{"title": "<b>All set</b>", "description": "Settings updated for A & B."}]);
    let markup = blade()?.render_str(
        recipe("## Command palette with shortcuts and toast feedback\n"),
        ValueMap::from([
            ("commands".into(), Value::Json(&commands)),
            ("toasts".into(), Value::Json(&toasts)),
        ]),
    )?;
    let root = assert_markup(&markup);
    let trigger = root
        .elements()
        .find(|el| el.tag == "button" && el.attr("data-bc-dialog-open") == Some("global-command"))
        .expect("command dialog trigger");
    assert!(trigger.elements().any(|el| el.tag == "kbd"
        && el.attr("class") == Some("kbd")
        && el.children == [Node::Text("⌘K".into())]));

    let dialog = by_id(&root, "global-command");
    assert_eq!(dialog.tag, "dialog");
    assert_eq!(dialog.attr("class"), Some("command-dialog"));
    assert_eq!(dialog.attr("data-bc-backdrop-close"), Some("true"));
    assert!(
        dialog
            .elements()
            .any(|el| el.children == [Node::Text("Open settings".into())])
    );

    let toaster = by_id(&root, "toaster");
    assert_eq!(toaster.tag, "ol");
    assert!(
        toaster
            .elements()
            .any(|el| el.tag == "h2" && el.children == [Node::Text("<b>All set</b>".into())])
    );
    assert!(
        toaster
            .elements()
            .any(|el| el.tag == "p" && el.children == [Node::Text("Settings updated for A & B.".into())])
    );
    assert!(markup.contains("&lt;b&gt;All set&lt;/b&gt;"));
    assert!(markup.contains("Settings updated for A &amp; B."));
    assert!(!markup.contains("<b>All set</b>"));
    Ok(())
}

#[test]
fn home_blade_example_renders_aliases_and_asset_directives() -> Result<()> {
    let template = between(HOME, "lang = \"blade\"\ncode = \"\"\"\n", "\"\"\"");
    let markup = blade()?.render_str(template, Default::default())?;
    let root = assert_markup(&markup);
    let email = by_id(&root, "email");
    assert_eq!(email.tag, "input");
    assert_eq!(email.attr("type"), Some("email"));
    assert!(email.attr("required").is_some());
    by_id(&root, "email-description");
    assert!(markup.contains("Save changes"));
    assert!(markup.contains("/vendor/basecoat/css/basecoat.cdn.min.css"));
    assert!(markup.contains("/vendor/basecoat/js/oxblade-basecoat.min.js"));
    Ok(())
}

#[test]
fn standalone_rust_examples_render_the_published_templates() -> Result<()> {
    let home = between(HOME, "lang = \"rust\"\ncode = \"\"\"\n", "\"\"\"");
    let quickstart = between(
        GETTING_STARTED,
        "## Minimal standalone example\n",
        "## Laravel for Rust setup",
    );
    let quickstart_source = between(quickstart, "```rust\n", "```");
    assert_eq!(
        quickstart_source,
        include_str!("../examples/quickstart.rs")
            .split_once("\n\n")
            .expect("example module documentation")
            .1
    );

    let env = blade()?;
    let billing = env.render_str(between(home, "r#\"", "\"#"), Default::default())?;
    assert_markup(&billing);
    assert!(billing.contains("Billing"));
    assert!(billing.contains(r#"<span class="badge">Active</span>"#));

    let status = env.render_str(between(quickstart_source, "r#\"", "\"#"), Default::default())?;
    let root = assert_markup(&status);
    assert_eq!(by_id(&root, "details").tag, "dialog");
    assert!(status.contains("Project status"));
    assert!(status.contains("Ready"));
    assert!(status.contains(r#"data-bc-dialog-open="details""#));
    assert!(status.contains(r#"data-bc-dialog-close="true""#));
    Ok(())
}

#[test]
fn getting_started_options_customize_tags_and_assets() -> Result<()> {
    // Registration from "Customizing prefixes and namespaces" in docs/getting-started.md.
    let options = Options::new()
        .namespace("ui")
        .prefix(Some("bc"))
        .tag_namespace(Some("bc"))
        .asset_base_url("/assets/basecoat");

    let blade = oxblade_basecoat::register_with(Environment::builder(MemoryLoader::new()), &options)?.build();

    let markup = blade.render_str(
        concat!(
            "<x-basecoat::button>Canonical</x-basecoat::button>",
            "<x-ui::button>Namespace</x-ui::button>",
            "<x-bc-button>Prefix</x-bc-button>",
            "<bc:button>Tag namespace</bc:button>\n",
            "@basecoatStyles\n@basecoatScripts",
        ),
        Default::default(),
    )?;
    let root = assert_markup(&markup);
    let labels: Vec<_> = root
        .elements()
        .filter(|el| el.tag == "button")
        .map(|el| el.children.as_slice())
        .collect();
    assert_eq!(
        labels,
        ["Canonical", "Namespace", "Prefix", "Tag namespace"].map(|label| [Node::Text(label.into())])
    );
    assert!(markup.contains("/assets/basecoat/css/basecoat.cdn.min.css"));
    assert!(markup.contains("/assets/basecoat/js/oxblade-basecoat.min.js"));
    Ok(())
}

#[test]
fn forms_guide_field_only_references_a_rendered_error() -> Result<()> {
    let section = between(FORMS, "## Form field wrapper", "## Custom select");
    let template = between(section, "```blade\n", "```");
    let env = blade()?;
    for error in [None, Some("Enter an email address.")] {
        let markup = env.render_str(
            template,
            ValueMap::from([("email_error".into(), error.map_or(Value::Null, Value::string))]),
        )?;
        let root = assert_markup(&markup);
        let input = by_id(&root, "account-email");
        assert_eq!(input.attr("aria-invalid"), error.map(|_| "true"));
        let described_by = input.attr("aria-describedby").expect("input description");
        assert_eq!(
            described_by.split_whitespace().count(),
            if error.is_some() { 2 } else { 1 }
        );
        for id in described_by.split_whitespace() {
            by_id(&root, id);
        }
    }
    Ok(())
}

#[cfg(feature = "laravel")]
#[tokio::test]
async fn home_laravel_example_registers_the_provider() {
    use laravel::{Application, testing::MakesHttpRequests};
    use oxblade_basecoat::BasecoatServiceProvider;
    use oxblade_laravel::{BladeEngine, BladeServiceProvider};

    let root = tempfile::tempdir().expect("temporary application root");
    let app = Application::configure()
        .for_testing(root.path())
        .with_providers(|providers| {
            providers.add(BladeServiceProvider::new(|_| BladeEngine::new()));
            providers.add(BasecoatServiceProvider);
        })
        .create();
    app.boot().await.expect("boot the example application");
    app.get("/vendor/basecoat/css/basecoat.cdn.min.css")
        .await
        .assert_ok();

    let section = between(
        GETTING_STARTED,
        "## Laravel for Rust setup",
        "## Customizing prefixes and namespaces",
    );
    assert_eq!(
        between(section, "```rust\n", "```"),
        include_str!("../examples/laravel.rs")
            .split_once("\n\n")
            .expect("example module documentation")
            .1
    );
}
