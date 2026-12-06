# Migrating from Basecoat

Move plain Basecoat UI v1.3.0 HTML templates and Nunjucks macros to `oxblade-basecoat` Blade components with CSP-safe triggers and automatic escaping.

## Plain HTML to Blade components

Plain Basecoat HTML relies on utility classes and inline `onclick` triggers:

```html
<div class="card">
  <header>
    <h2>Project status</h2>
  </header>
  <section>
    <span class="badge">Ready</span>
    <button
      type="button"
      class="btn-outline"
      onclick="document.getElementById('details').showModal()"
    >
      View details
    </button>
  </section>
</div>
```

In `oxblade-basecoat`, compose typed components (with either canonical `<x-basecoat::*>` or short `<x-bc-*>` tags) and replace inline `onclick` calls with `data-bc-*` attributes handled by `oxblade-basecoat.min.js`:

```blade
<x-basecoat::card>
    <x-basecoat::card.header title="Project status" />
    <x-basecoat::card.content>
        <x-basecoat::badge>Ready</x-basecoat::badge>
        <x-basecoat::button variant="outline" data-bc-dialog-open="details">
            View details
        </x-basecoat::button>
    </x-basecoat::card.content>
</x-basecoat::card>
```

## Nunjucks macros to Blade components

Basecoat's 11 Nunjucks macros pass snake_case options and raw HTML strings such as `footer`:

```jinja
{% call dialog(
  id="edit-profile",
  trigger="Edit profile",
  title="Edit profile",
  description="Update your account details.",
  footer='<button type="button" class="btn">Save</button>',
  trigger_attrs={"class": "btn", "data-variant": "outline"},
  close_on_overlay_click=true
) %}
  <p>Profile fields</p>
{% endcall %}
```

In `oxblade-basecoat`, snake_case options become kebab-case props, macro bodies become the default slot, and markup-bearing sections (`footer`, `header`, `trigger`, `icon`) move into named Blade slots so structured data props never emit unescaped HTML:

```blade
<x-basecoat::dialog
    id="edit-profile"
    trigger="Edit profile"
    title="Edit profile"
    description="Update your account details."
    :trigger-attrs="trigger_attrs"
    :close-on-overlay-click="true"
>
    <p>Profile fields</p>
    <x-slot:footer>
        <x-basecoat::button variant="outline" data-bc-dialog-close="true">Cancel</x-basecoat::button>
        <x-basecoat::button type="submit">Save</x-basecoat::button>
    </x-slot:footer>
</x-basecoat::dialog>
```

All 11 interactive macro components are checked structurally in CI against fixtures rendered by Basecoat UI v1.3.0 with Nunjucks 3.2.4.

## Macro and HTML mapping

| Basecoat HTML or Nunjucks | `oxblade-basecoat` (canonical / short alias) | Notes |
| --- | --- | --- |
| `<button class="btn">` / `btn-outline` / `btn-destructive` | `<x-basecoat::button variant="...">` / `<x-bc-button>` | Supports `variant`, `size`, and `href` link buttons. |
| `<div class="card">` | `<x-basecoat::card>` + `.header`, `.content`, `.footer` | Accepts `title`/`description` props or named slots. |
| `<label class="label">` + `<input class="input">` | `<x-basecoat::field>` + `<x-basecoat::input>` | Automatically wires label, description, and error state. |
| `combobox(...)` macro | `<x-basecoat::combobox id="..." />` | Explicit `id` required; options passed via `:items`. |
| `command(...)` / `command_dialog(...)` | `<x-basecoat::command id="..." />` / `<x-basecoat::command-dialog id="..." />` | Trigger with `data-bc-dialog-open="<id>"`; add `manual-filter` on `<x-basecoat::command-dialog>` for server-ranked results. |
| `dialog(...)` macro | `<x-basecoat::dialog id="...">` | Pass HTML footers via `<x-slot:footer>`; uses `data-bc-*` instead of `onclick`. |
| `dropdown_menu(...)` macro | `<x-basecoat::dropdown-menu id="..." />` | Pass trigger markup via `<x-slot:trigger>` and entries via `:items`. |
| `popover(...)` macro | `<x-basecoat::popover id="...">` | Supports `side` and `align` props plus `<x-slot:trigger>`. |
| `select(...)` macro | `<x-basecoat::select id="..." />` | Supports `:items` or `<x-basecoat::select.option>` / `.group` children. |
| `sidebar(...)` macro | `<x-basecoat::sidebar id="...">` | Pass HTML headers/footers via `<x-slot:header>` and `<x-slot:footer>`. |
| `tabs(...)` macro | `<x-basecoat::tabs id="..." />` | Explicit `id` required; supports `:tabsets` or child slots. |
| `toaster(...)` / `toast(...)` | `<x-basecoat::toaster>` / `<x-basecoat::toast>` | Keep one `<x-basecoat::toaster>` per page; structured `onclick` keys are ignored. |
| CDN `<link>` / `<script>` tags | `@basecoatStyles` + `@basecoatScripts` (or component tags) | Adds `integrity="sha384-..."`, per-request CSP `nonce="..."`, and `data-navigate-once` on external scripts. |
| Inline dark-mode `<script>` in `<head>` | `@basecoatThemeScript` / `<x-basecoat::theme-script />` | Reads `localStorage.themeMode` and attaches the request CSP nonce. |

## Key differences from upstream Basecoat

- **Explicit `id` required on interactive components:** Linked-ARIA components (`dialog`, `alert-dialog`, `select`, `combobox`, `tabs`, `dropdown-menu`, `popover`, `sidebar`, `sheet`, `drawer`, `command`, `command-dialog`, `input-otp`) require a non-empty `id` with no ASCII whitespace or control characters so loops never create colliding IDs.
- **No inline JS handlers:** Dialog triggers, close buttons, backdrop clicks, and theme toggles emit `data-bc-*` attributes instead of inline `onclick` / `onpointerdown` handlers, allowing strict `script-src 'nonce-...'` CSP without `'unsafe-inline'`.
- **Slots for HTML, escaping for data props:** Scalar props and strings inside `:items`, `:tabsets`, `:toasts`, and `:menu` are always HTML-escaped. Pass inline SVG icons (such as `<x-lucide-... />`) or rich markup through slots.
- **Strict URL and `*_attrs` validation:** URL-bearing attributes (`href`, `src`, `action`) reject `javascript:`, `vbscript:`, `data:`, and protocol-relative `//` URLs. Data-driven `*_attrs` maps enforce a safe allowlist and drop reserved ARIA/behavior attributes.
- **Vue `:attr` bindings:** Because single-colon `:class` is a Blade expression binding, write `::class="{ active: isSorted }"` so `oxblade` emits literal `:class="..."` for Vue.

## Next steps

- [Getting started](getting-started.md) — install the crate, configure prefixes/namespaces, and wire `BasecoatServiceProvider`.
- [Assets and theming](assets-and-theming.md) — pinned assets, SRI, CSP nonces, Tailwind CSS v4, dark mode, and RTL.
- [Cookbook](cookbook.md) — complete tested screens for settings forms, data tables, and command palettes.
- [Security](security.md) — escaping rules, allowlists, URL validation, and depth/item limits.
- [Troubleshooting](troubleshooting.md) — `oxblade_basecoat::Error` lookup table and common render fixes.
