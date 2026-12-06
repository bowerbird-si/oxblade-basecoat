# Assets and theming

Serve pinned Basecoat v1.3.0 assets with SRI and CSP nonces, publish files for a CDN, integrate Tailwind CSS v4, or enable dark mode and RTL.

## Asset and theming helpers

| Component | Directive | Key props / arguments | Behavior |
| --- | --- | --- | --- |
| `<x-basecoat::styles />` | `@basecoatStyles` | `typeset: bool`, `integrity: bool`, `nonce: string` | Links Basecoat CSS (plus optional `typeset.min.css`), with `sha384` SRI and request CSP nonce. |
| `<x-basecoat::scripts />` | `@basecoatScripts` | `modules: list`, `chart: bool`, `integrity: bool`, `nonce: string` | Loads `all.min.js` (or `basecoat.min.js` + selected modules + optional `chart.min.js`) and `oxblade-basecoat.min.js` with `data-navigate-once`. |
| `<x-basecoat::theme-script />` | `@basecoatThemeScript` | `nonce: string` | Inline `<head>` script applying `html.dark` from `localStorage.themeMode` / `prefers-color-scheme` before first paint. |
| `<x-basecoat::theme-switcher />` | — | Button attributes (`variant`, `size`, `class`) | CSP-safe theme toggle button wired via `data-bc-*` with no inline `onclick`. |
| `<x-basecoat::direction />` | — | `dir` (`ltr`/`rtl`/`auto`), `lang` | Wraps localized RTL/LTR regions with Basecoat's logical CSS properties. |

## Pinned assets through Laravel for Rust

`BasecoatServiceProvider` embeds 22 pinned assets (20 upstream Basecoat v1.3.0 files plus 2 companion script files, `oxblade-basecoat.js` and `oxblade-basecoat.min.js`) and mounts them at `/vendor/basecoat/...`.

Place `@basecoatStyles` in `<head>` and `@basecoatScripts` before `</body>`, or use the component tags when passing options:

```blade
<head>
    @basecoatThemeScript
    <x-basecoat::styles :typeset="true" />
</head>
<body>
    @yield('content')
    <x-basecoat::scripts />
</body>
```

- **Subresource Integrity (SRI):** enabled by default (`integrity="sha384-..."`). In Laravel, hashes are computed against published overrides under `public/vendor/basecoat/` when present, falling back to the embedded bytes.
- **CSP nonces:** when `laravel::view::csp_nonce()` is set for the request, `<x-basecoat::styles />`, `<x-basecoat::scripts />`, `<x-basecoat::theme-script />`, and their directive counterparts automatically include `nonce="..."`.
- **Selective JavaScript modules:** pass `:modules="['select', 'tabs']"` to `<x-basecoat::scripts />` to load only `basecoat.min.js`, those component controllers, and `oxblade-basecoat.min.js`. Pass `:chart="true"` to add `chart.min.js` when rendering `<x-basecoat::chart>` with Chart.js.

## Publishing static assets

Copy all pinned CSS and JS files into your public folder so a reverse proxy or CDN can serve them directly:

```sh
cargo run -- basecoat:publish
cargo run -- basecoat:publish --path public/assets/basecoat --force
```

Or call `oxblade_basecoat::assets::publish(Path::new("public/vendor/basecoat"), false)` from Rust. Existing files are skipped unless `force` is `true`, and paths containing `..` or null bytes are rejected.

## Using Basecoat directly with Tailwind CSS v4

If your application already compiles Tailwind CSS v4, you do not need `basecoat.cdn.min.css`.

### Option A: npm (`basecoat-css@1.3.0`)

Install `basecoat-css` pinned to `1.3.0` and import it after Tailwind in your main stylesheet:

```css
@import "tailwindcss";
@import "basecoat-css";
```

To pick one of Basecoat v1.3.0's style packs (`vega`, `nova`, `maia`, `lyra`, `mira`, `luma`, `sera`, `rhea`), import that style instead:

```css
@import "tailwindcss";
@import "basecoat-css/nova.css";
```

### Option B: Standalone Tailwind CLI (no npm)

Run `basecoat:publish` and import the published single-file source `css/basecoat.bundle.css` after `@import "tailwindcss";` in your input CSS. Then omit `@basecoatStyles` and keep `@basecoatScripts` so Basecoat's interactive controllers and `oxblade-basecoat.min.js` stay wired.

## Dark mode

Basecoat toggles dark mode with the `dark` class on `<html>` and stores the user's choice in `localStorage` under the key `themeMode` (`"dark"` or `"light"`). Basecoat's runtime exposes `window.basecoat.theme.get()`, `.set(mode)`, and `.toggle()`, and dispatches `basecoat:themechange`.

- Add `<x-basecoat::theme-script />` (or `@basecoatThemeScript`) inside `<head>` to apply `html.dark` before first paint without flashing light mode.
- Add `<x-basecoat::theme-switcher />` in your header bar to let users toggle themes without inline `onclick` handlers.
- If your application already sets `class="dark"` on `<html>` on the server (for example from a session or cookie), simply omit `<x-basecoat::theme-script />` so your server-rendered theme stays in charge.

## Right-to-left (RTL) layouts

Basecoat CSS uses logical properties (`ms-*`, `me-*`, `ps-*`, `pe-*`, `inline-start`, `inline-end`). Set `dir="rtl"` on `<html>` for full RTL pages, or wrap localized regions with `<x-basecoat::direction dir="rtl" lang="ar">`.

## DOM updates and navigation

Use the same Basecoat scripts in your shared layout. The asset helper marks
external scripts with `data-navigate-once` so Livewire and OxWire do not replay
unchanged script tags on navigation. On DOM morphs, Basecoat initializes inserted
component roots. The companion restores runtime markers removed from retained
roots and refreshes command menus, dropdown menus, and tabs when their contents
change. If a command input or menu
or a dropdown trigger, popover, or menu is replaced, the companion rebinds that
controller to the new elements.

After a body swap such as `wire:navigate`, the companion reconnects Basecoat's
observer. It does not rewrite `aria-checked` on dropdown items, so a retained
item keeps its checked state unless the morph supplies a new value. When a
component root is replaced, the new root starts from its rendered markup.
If you publish the assets, run `basecoat:publish --force` after upgrading to pick up
the new companion script.

## Next steps

- [Getting started](getting-started.md) — install the crate and configure `BasecoatServiceProvider` or `Options`.
- [Migrating from Basecoat](migrating-from-basecoat.md) — replace Basecoat CDN links and inline dark-mode snippets with asset directives.
- [Security](security.md) — CSP `script-src 'nonce-...'` setup and escaping guarantees.
- [Troubleshooting](troubleshooting.md) — unknown script modules and server-rendered dark mode conflicts.
