# Navigation

Build application navigation with Basecoat sidebars, tabs, breadcrumbs, pagination bars, dropdown menus, and keyboard-first command palettes.

All linked-ARIA navigation components (`sidebar`, `tabs`, `dropdown-menu`, `command`, `command-dialog`) require an explicit, valid `id` prop so repeated components and loops never collide.

## Sidebar (`<x-basecoat::sidebar>`)

Matches Basecoat's `sidebar` macro and `sidebar.min.js`. Requires `id`.

- Props: `id` *(required)*, `label` (default `"Sidebar navigation"`), `open: Option<bool>` (default `true`), `side` (`left` or `right`), `header`, `footer`, `menu` (structured items: `group`, `submenu`, `separator`, `item`), `breakpoint`, `initial_open`, `initial_mobile_open`, `main_attrs`, `header_attrs`, `content_attrs`, `footer_attrs`.
- Slots: `<x-slot:header>`, `<x-slot:footer>`, default slot (used when `:menu` is omitted, composable with `<x-basecoat::sidebar.group>` and `<x-basecoat::sidebar.item>`).

```blade
<x-basecoat::sidebar id="app-sidebar" label="Workspace navigation">
    <x-slot:header><strong>Acme CRM</strong></x-slot:header>
    <x-basecoat::sidebar.group id="nav-main" label="Main">
        <x-basecoat::sidebar.item href="/contacts" :current="true">Contacts</x-basecoat::sidebar.item>
        <x-basecoat::sidebar.item href="/deals">Deals</x-basecoat::sidebar.item>
    </x-basecoat::sidebar.group>
</x-basecoat::sidebar>
```

## Tabs (`<x-basecoat::tabs>`)

Matches Basecoat's `tabs` macro and `tabs.min.js`. Requires `id`.

- Props: `id` *(required)*, `tabsets` (`tab`, optional `panel`, `tab_attrs`, `panel_attrs`), `default_tab_index` (1-based, default `1`), `main_attrs`, `tablist_attrs` (pass `data-variant: "line"` or `aria-orientation: "vertical"`).
- When a tabset has no `panel`, `oxblade-basecoat` omits `aria-controls` on that tab button so there is never a dangling ARIA reference.
- For rich HTML inside tab labels or panels, omit `:tabsets` and compose `<x-basecoat::tabs.tab>` and `<x-basecoat::tabs.panel>`.

```blade
<x-basecoat::tabs id="record-tabs" :tabsets="tabsets" :default-tab-index="1" />
```

## Breadcrumb (`<x-basecoat::breadcrumb>`)

Renders `<nav class="breadcrumb" aria-label="Breadcrumb"><ol>...</ol></nav>`.

- Props: `items` (`label`, optional `href`, `current: bool`), `separator` (`chevron` or `slash`).
- Alternatively pass custom `<li>` markup in the default slot.

```blade
<x-basecoat::breadcrumb :items="trail" separator="chevron" />
```

## Pagination (`<x-basecoat::pagination>`)

Renders `<nav role="navigation" aria-label="pagination">` with Basecoat button styles and `aria-current="page"`.

- Props: `current`, `total`, `base_url` (validated), `previous_url`, `next_url`, `previous_label`, `next_label`. Or supply custom list items in the default slot.

```blade
<x-basecoat::pagination :current="page" :total="last_page" base-url="/contacts?page=" />
```

## Dropdown menu (`<x-basecoat::dropdown-menu>`)

Matches Basecoat's `dropdown_menu` macro and `dropdown-menu.min.js`. Requires `id`.

- Props: `id` *(required)*, `trigger` (or `<x-slot:trigger>`), `items` (`group`, `separator`, `item`), `main_attrs`, `trigger_attrs`, `popover_attrs`, `menu_attrs`.
- Omit `:items` to compose `<x-basecoat::dropdown-menu.item>` children in the default slot.

```blade
<x-basecoat::dropdown-menu id="row-actions-42" trigger="Actions" :trigger-attrs="{ 'class': 'btn', 'data-variant': 'outline' }">
    <x-basecoat::dropdown-menu.item href="/contacts/42">View</x-basecoat::dropdown-menu.item>
    <x-basecoat::dropdown-menu.item :disabled="true">Archive</x-basecoat::dropdown-menu.item>
</x-basecoat::dropdown-menu>
```

## Command menu (`<x-basecoat::command>`, `<x-basecoat::command-dialog>`)

Matches Basecoat's `command` and `command_dialog` macros (`command.min.js`). Both require `id`.

- Props: `id` *(required)*, `items` (`group`, `separator`, `item` with optional `keywords`, `disabled`, `attrs`), `placeholder` (default `"Type a command or search..."`), `empty_text` (default `"No results found."`), `main_attrs` / `dialog_attrs`, `input_attrs`, `menu_attrs`.
- `<x-basecoat::command-dialog>` adds `open: bool` and `close_on_overlay_click: Option<bool>` (default `true`, emitting CSP-safe `data-bc-backdrop-close="true"` with no inline `onclick`).

For server-ranked results, pass the boolean `manual-filter` prop on the dialog:

```blade
<x-basecoat::command-dialog id="palette" manual-filter :items="results" />
```

This emits `data-filter="manual"` on the inner `.command` div. Basecoat keeps
the returned order and keyboard navigation without applying its own substring
filter. The server supplies the results. Basecoat skips entries marked
`aria-hidden="true"` or disabled when navigating. Omit the prop (or bind it to
`false`) to keep client filtering. Putting `data-filter` on the outer dialog
does not change filtering.

See [Recipe 3 in the Cookbook](cookbook.md#command-palette-with-shortcuts-and-toast-feedback) for a button-triggered command dialog with a keyboard shortcut listener and toast feedback.
