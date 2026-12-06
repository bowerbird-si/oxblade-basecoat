# Troubleshooting

Diagnose common render errors, asset loading issues, dark mode conflicts, and frontend attribute forwarding traps in `oxblade-basecoat`.

## Error reference (`oxblade_basecoat::Error`)

Component rendering converts package errors into `oxblade::error::Error` (`ErrorKind::Limit` for `LimitExceeded`, and `ErrorKind::Render` for all other package errors):

| Variant | Message / `ErrorKind` | Cause | Fix |
| --- | --- | --- | --- |
| `InvalidConfig(msg)` | `<msg>` (`Render`) | Incompatible `Options` (e.g. `tag_namespace` without `prefix`) or invalid prop choice. | Keep `.prefix(Some(...))` with `.tag_namespace(...)` and use documented prop values. |
| `InvalidId` | `invalid component ID` (`Render`) | Interactive component `id` is empty, oversized, or contains ASCII whitespace/control characters. | Pass a stable, non-empty `id` (e.g. `id="row-{{ row.id }}"`). |
| `InvalidAttributeName` | `invalid HTML attribute name` (`Render`) | An attribute key cannot appear in valid HTML syntax. | Use valid ASCII HTML attribute names. |
| `DisallowedAttribute(name)` | `disallowed secondary attribute "<name>"` (`Render`) | A `*_attrs` map included `on*`, `srcdoc`, `formaction`, `data-hx-*`, `data-bc-*`, `data-basecoat-component`, `data-*-initialized`, or an attribute outside the allowlist. | Move static attributes onto the component tag or use allowlisted `aria-*` / `data-*` attributes. |
| `InvalidAttributeValue` | `expected a scalar HTML attribute value` (`Render`) | A non-scalar array/object value was supplied for an HTML attribute. | Pass plain strings, numbers, or booleans. |
| `UnsafeUrl` | `unsafe or empty URL` (`Render`) | URL uses `javascript:`, `vbscript:`, `data:`, protocol-relative `//`, backslashes, or control characters. | Use relative paths or `http:`, `https:`, `mailto:`, `tel:` URLs. |
| `LimitExceeded(msg)` | `<msg>` (`Limit`) | Recursive item tree exceeded `MAX_DEPTH = 16` or `MAX_ITEMS = 2_000`. | Paginate or flatten large menus, selects, or command lists. |
| `UnknownAssetModule(name)` | `unknown Basecoat script module "<name>"` (`Render`) | `:modules` included a name not in the pinned Basecoat v1.3.0 allowlist. | Use one of the 15 supported module names or omit `:modules`. |
| `InvalidAssetDestination` | `invalid Basecoat asset destination` (`Render`) | `assets::publish` received an empty path, `..` traversal, null byte, or non-directory destination. | Pass a clean target path such as `public/vendor/basecoat`. |
| `AssetIo(err)` | `Basecoat asset I/O: <err>` (`Render`) | Filesystem error while publishing pinned assets. | Verify directory permissions and available disk space. |
| `Blade(err)` | Forwarded `oxblade::error::Error` | Underlying template compilation or evaluation error. | Check the inner `oxblade` diagnostic and span. |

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

## Reserved ARIA or behavior attributes silently dropped from `*_attrs`

- **Symptom:** Passing `id`, `role`, `type`, `aria-controls`, `aria-labelledby`, `aria-describedby`, `data-popover`, `data-format`, `data-close-on-select`, or `data-auto-highlight` inside a secondary `*_attrs` map does not override the component's generated attribute.
- **Cause:** Component-owned ARIA relationship and Basecoat controller attributes are reserved so data-driven maps cannot break accessibility wiring or select/combobox behavior.
- **Fix:** Configure the component through its dedicated props (`id`, `close-on-select`, `format`, etc.) instead of overriding internal controller attributes in `*_attrs`.

## Next steps

- [Getting started](getting-started.md) — install the crate, register providers, and configure prefixes.
- [Migrating from Basecoat](migrating-from-basecoat.md) — map Basecoat HTML and Nunjucks macros to Blade components.
- [Assets and theming](assets-and-theming.md) — pinned assets, SRI, CSP nonces, Tailwind CSS v4, and dark mode.
- [Security](security.md) — escaping rules, allowlists, URL validation, and depth/item limits.
