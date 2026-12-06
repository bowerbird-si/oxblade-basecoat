# Troubleshooting

Diagnose common render errors, asset loading issues, dark mode conflicts, and frontend attribute forwarding traps in `oxblade-basecoat`.

## Missing or invalid `id` error on interactive components

- **Symptom:** Rendering `<x-basecoat::dialog>`, `<x-basecoat::select>`, `<x-basecoat::tabs>`, `<x-basecoat::dropdown-menu>`, `<x-basecoat::popover>`, `<x-basecoat::combobox>`, `<x-basecoat::sidebar>`, `<x-basecoat::sheet>`, `<x-basecoat::drawer>`, `<x-basecoat::command>`, `<x-basecoat::command-dialog>`, `<x-basecoat::alert-dialog>`, or `<x-basecoat::input-otp>` fails with `ErrorKind::Render` (`invalid component id` or missing field `id`).
- **Cause:** Linked-ARIA components require an explicit, non-empty `id` containing no ASCII whitespace or control characters so repeated renders and loops never produce colliding IDs.
- **Fix:** Supply a stable, unique `id`, such as `id="edit-profile"` or `id="row-menu-{{ row.id }}"` inside `@foreach`.

## `unsafe URL` render error

- **Symptom:** A link button, badge, avatar, breadcrumb, pagination, attachment, sidebar item, or toast action fails with `ErrorKind::Render` (`unsafe URL`).
- **Cause:** The URL uses a disallowed scheme (`javascript:`, `vbscript:`, `data:`), starts with protocol-relative `//`, contains a backslash, or contains ASCII control characters.
- **Fix:** Use a relative path (`/contacts/42`, `#section`, `?page=2`) or an explicit `http:`, `https:`, `mailto:`, or `tel:` URL.

## `disallowed attribute` error in `*_attrs` maps

- **Symptom:** Passing `:trigger-attrs`, `:main-attrs`, `:dialog-attrs`, or another secondary attribute map fails with `ErrorKind::Render`.
- **Cause:** Secondary data-driven attribute maps reject all `on*` event handlers, `srcdoc`, `formaction`, and attributes outside the safe allowlist.
- **Fix:** Move static template attributes directly onto the component tag, or use `data-*` / `aria-*` attributes and delegated event listeners.

## `tag_namespace` fails during `register_with`

- **Symptom:** `oxblade_basecoat::register_with` returns `ErrorKind::Render`.
- **Cause:** `Options::tag_namespace(Some("bc"))` was set while `Options::prefix(None)` disabled short aliases. `oxblade`'s `tag_namespace` rewrites `<bc:button>` to `<x-bc-button>`.
- **Fix:** Keep `.prefix(Some("bc"))` enabled whenever `.tag_namespace(Some("bc"))` is configured.

## Vue `:class` evaluated by Blade instead of reaching the browser

- **Symptom:** Writing `<x-basecoat::table.th :class="{ active: isSorted }">` causes a Blade expression error.
- **Cause:** Single-colon `:attr` in `oxblade` (as in Laravel Blade) is a server-side bound prop expression.
- **Fix:** Escape Vue shorthand bindings with a double colon: `::class="{ active: isSorted }"`. `oxblade` strips one colon and renders literal `:class="..."`. Attributes like `@click`, `v-if`, `v-model`, `wire:click`, and `hx-get` pass through directly.

## Unknown JavaScript module in `<x-basecoat::scripts>`

- **Symptom:** `<x-basecoat::scripts :modules="['unknown']" />` fails with `ErrorKind::Render`.
- **Cause:** Only pinned Basecoat v1.3.0 module names are accepted (`accordion`, `carousel`, `chart`, `code-block`, `combobox`, `command`, `drawer`, `dropdown-menu`, `input-otp`, `popover`, `range`, `select`, `sidebar`, `tabs`, `toast`).
- **Fix:** Pass valid Basecoat module names, or omit `:modules` to load the bundled `all.min.js`.

## Server-rendered dark mode flashes or gets overwritten

- **Symptom:** Your app already sets `class="dark"` on `<html>` from a cookie, but the page flips back on load.
- **Cause:** `<x-basecoat::theme-script />` reads `localStorage.getItem('themeMode')` and `prefers-color-scheme: dark` and updates `html.dark`.
- **Fix:** Omit `<x-basecoat::theme-script />` when the server already controls `html.dark`, or synchronize your cookie with the `basecoat:themechange` event.
