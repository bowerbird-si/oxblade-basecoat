# oxblade-basecoat specification

`oxblade-basecoat` provides Blade components and pinned assets for [Basecoat UI](https://github.com/hunvreus/basecoat) v1.3.0 on [oxblade](https://oss.bowerbird.si/oxblade/) and Laravel for Rust.

## Scope and non-goals

- **Target upstream:** Basecoat UI tag `1.3.0` (commit `90f3646482571326725038cc93f5ab7c9feb02af`, npm `basecoat-css@1.3.0`).
- **Scope:**
  - All 57 Basecoat v1.3.0 component surfaces (covering all 11 public Nunjucks macros across 9 upstream template files plus all CSS-first and interactive components).
  - Blade `$attributes` merging and named/default slots on every component.
  - Pinned Basecoat v1.3.0 CSS and JavaScript assets plus a CSP-safe companion listener (`oxblade-basecoat.min.js`).
  - Framework-free `oxblade` registration (`--no-default-features`) and a `laravel` feature (enabled by default) supplying `BasecoatServiceProvider`, `/vendor/basecoat/` asset routes, `basecoat:publish`, SRI/CSP-nonce directives, and an opt-in dark mode helper.
- **Non-goals:**
  - Do not bundle LGPL or external charting libraries (`simple-datatables`, `Chart.js`). Basecoat's `data-table` pattern maps to server-driven tables built on `table` + `pagination` + `sheet`/`popover`; `chart` wraps `<canvas>` for consumers supplying Chart.js alongside Basecoat's `chart.min.js`.
  - Do not bundle a JavaScript bundler or Tailwind CSS compiler.

## Public API

### Registration (`oxblade` core, no framework required)

```rust
use oxblade::engine::Environment;
use oxblade::loader::MemoryLoader;

let builder = Environment::builder(MemoryLoader::new());
let env = oxblade_basecoat::register(builder)?.build();
```

`oxblade_basecoat::register_with(builder, &Options)` supports:
- `Options::namespace(name)` (default `"basecoat"`): canonical `<x-basecoat::button>` tags; custom namespaces add exact aliases `<x-ui::button>` pointing at `"basecoat::button"`.
- `Options::prefix(Option<&str>)` (default `Some("bc")`): exact short aliases `<x-bc-button>` pointing at `"basecoat::button"`.
- `Options::tag_namespace(Option<&str>)` (default `None`): enables `<bc:button>` via `oxblade`'s `tag_namespace` (requires matching short aliases to be enabled).
- `Options::asset_base_url(url)`: explicit URL prefix for standalone `<x-basecoat::styles />` and `<x-basecoat::scripts />` renders without Laravel.

### Laravel adapter (`laravel` feature)

- `BasecoatServiceProvider`:
  - `config(&self, config, env)`: initializes `BasecoatConfig` if absent and registers Blade extensions via `oxblade_laravel::try_register_blade_extensions`.
  - `register(&self, app)`: mounts embedded assets at `/vendor/basecoat/` via `app.routing().assets("basecoat", laravel::embed!("resources/assets"))` and registers the `basecoat:publish` Artisan command.
- Directives and asset components:
  - `@basecoatStyles` / `<x-basecoat::styles />`: emits `<link rel="stylesheet" href="...">` (default `basecoat.cdn.min.css`, optional `typeset = true`, optional `integrity` SRI).
  - `@basecoatScripts` / `<x-basecoat::scripts />`: emits `<script src="..." defer integrity="sha384-..." nonce="...">` for `all.min.js` (or selected modules) plus `oxblade-basecoat.min.js`.
  - `@basecoatThemeScript` / `<x-basecoat::theme-script />`: opt-in inline `<script nonce="...">` reading `localStorage.getItem('themeMode')` and `prefers-color-scheme: dark` to toggle `html.dark` before first paint.

Directive arguments are optional and can be positional or named. Their order is
`@basecoatStyles(typeset, integrity, nonce)`, `@basecoatScripts(modules, chart, integrity, nonce)`,
and `@basecoatThemeScript(nonce)`. For example, `@basecoatScripts(modules: ['tabs'], chart: true)`
loads the core script, tabs, the companion, and the Chart.js adapter. Named arguments can be
omitted to inherit the defaults. The default stylesheet excludes typeset, external tags include
SRI, and in Laravel the nonce defaults to the current request's CSP nonce.

## Component contract

### Explicit IDs

Components that link elements via `id`, `aria-controls`, `aria-labelledby`, or `aria-describedby` (`dialog`, `alert-dialog`, `drawer`, `sheet`, `popover`, `dropdown-menu`, `select`, `combobox`, `command`, `command-dialog`, `tabs`, `sidebar`, `input-otp`) require a non-empty, valid `id` prop. Omitting `id` or passing ASCII whitespace/control characters returns an `oxblade::error::Error` (`ErrorKind::Render`). `toaster` defaults to `id="toaster"` as a documented singleton matching Basecoat's `#toaster` selector.

### Escaping, slots, and attributes

1. **Default escaping:** Every scalar prop, attribute value, text node, and string inside structured props (`:items`, `:tabsets`, `:toasts`) is HTML-escaped.
2. **Trusted markup via slots only:** Because `oxblade`'s Serde component prop decoder does not preserve `Value::Html` provenance, structured prop strings are always escaped plain text. Rich markup (such as `<x-lucide-... />` icons or rich headers/panels) is passed via rendered Blade slots (`slot`, `icon`, `header`, `footer`, `title`, `description`, `trigger`, `action`, `actions`, `content`, `empty`) or composable sub-components.
3. **Slot precedence:** When both a text prop (e.g. `title`) and a matching named slot (`<x-slot:title>`) are supported, non-empty slot content wins; empty or omitted slots fall back to the escaped prop. In `cx.plain_text()` mode, rendered slot text is HTML-escaped before insertion.
4. **Attribute merging:** Component props are consumed by the typed struct constructor. Remaining template attributes (`class`, `style`, `id`, `disabled`, `aria-*`, `data-*`, `v-*`, `::class`, `@click`, `wire:*`, `hx-*`) merge via `oxblade::attributes::AttributeBag`.
5. **Secondary attribute maps:** Data-driven maps (`:main-attrs`, `:trigger-attrs`, `:popover-attrs`, `:menu-attrs`, `:input-attrs`, `:listbox-attrs`, `:hidden-input-attrs`, `:dialog-attrs`, `:header-attrs`, `:body-attrs`, `:footer-attrs`, `:tablist-attrs`, `:tab-attrs`, `:panel-attrs`, `:sidebar-attrs`, `:nav-attrs`, `:content-attrs`, `:attrs`) accept only allowlisted attribute names (all `on*` handlers, `srcdoc`, and `formaction` are rejected), and URL-bearing attributes (`href`, `src`, `action`) are validated after merging.
6. **CSP-clean interactivity:** Dialog open/close, dialog backdrop close, and theme toggle emit `data-bc-*` attributes wired by `oxblade-basecoat.min.js` rather than inline `onclick`/`onpointerdown` handlers.
7. **Server-ranked commands:** The optional boolean `manual-filter` on `command-dialog` sets `data-filter="manual"` on the inner command element. Without it, Basecoat filters commands by substring as usual.
7. **Bounds:** Recursive item trees enforce `MAX_DEPTH = 16`, `MAX_ITEMS = 2_000`, and bounded output via `oxblade::extend::Output`.

## Component groups (Basecoat v1.3.0)

1. **Actions:** `button`, `button-group`, `toggle`, `toggle-group`, `theme-switcher`.
2. **Forms:** `label`, `input`, `textarea`, `checkbox`, `radio`, `radio-group`, `switch`, `slider`, `native-select`, `select`, `combobox`, `input-group`, `input-otp`, `field`.
3. **Layout:** `card` (`card.header`, `card.content`, `card.footer`), `accordion` (`accordion.item`), `collapsible`, `separator`, `scroll-area`, `aspect-ratio`, `direction`, `item`.
4. **Navigation:** `sidebar` (`sidebar.group`, `sidebar.item`), `tabs` (`tabs.tab`, `tabs.panel`), `breadcrumb`, `pagination`, `dropdown-menu` (`dropdown-menu.item`), `command`, `command-dialog`.
5. **Overlays:** `dialog`, `alert-dialog`, `popover`, `drawer`, `sheet`, `tooltip`.
6. **Feedback:** `alert`, `badge`, `toast`, `toaster`, `progress`, `skeleton`, `spinner`, `empty`, `marker`.
7. **Data & Media:** `table` (`table.head`, `table.body`, `table.foot`, `table.row`, `table.th`, `table.td`), `avatar`, `avatar-group`, `kbd`, `carousel`, `code-block`, `chart`, `attachment`, `bubble`, `message`, `trace`.
8. **Assets & Theme:** `styles`, `scripts`, `theme-script`.

## Pinned assets (`basecoat-css@1.3.0`)

Source: `https://registry.npmjs.org/basecoat-css/-/basecoat-css-1.3.0.tgz` (git tag `1.3.0`, commit `90f3646482571326725038cc93f5ab7c9feb02af`).

| Crate path (`resources/assets/...`) | Upstream path (`dist/...`) | SHA-256 |
| --- | --- | --- |
| `css/basecoat.bundle.css` | `basecoat.bundle.css` | `2d03cf002af5a9e191613a76bb871f5b35c87a45f878203bd8cdf114c500b031` |
| `css/basecoat.cdn.min.css` | `basecoat.cdn.min.css` | `f149b0b6a4357b1b7fd8be4cafe1116d7bb92795195e6cd529d79f6a86cb8d9d` |
| `css/typeset.cdn.min.css` | `typeset.cdn.min.css` | `f2439ed8d962cd3acf0b3b621b9b6727ef9ba1a4d2f0010bd43a3483a4eda63a` |
| `js/accordion.min.js` | `js/accordion.min.js` | `d6bffc2cc4139517a8b4bdac7a56951c7fd2aeceb03d0870f207d44bd13d0245` |
| `js/all.min.js` | `js/all.min.js` | `41f572dede3365378781fae9f0d1218f2ae2783f1a5496ace26bb67fda2e6b6b` |
| `js/basecoat.min.js` | `js/basecoat.min.js` | `93fa012baa09fa49a06d411da3ced2176a121e45ae977955ecf82c5bd3eb6a50` |
| `js/carousel.min.js` | `js/carousel.min.js` | `aa7ec3dd60305439670421ee0cb4f5a4e2c44e4fbde3915632fcd35fb525146d` |
| `js/chart.min.js` | `js/chart.min.js` | `4e82a2bc45d8ae9f5fc74341d38e71b6bfd4d691075f0cd08fd8ed6b01feff5c` |
| `js/code-block.min.js` | `js/code-block.min.js` | `3c8bee28df789bec39f954a3c23c0717e1ace011e89d5d28fe382a85d32f805a` |
| `js/combobox.min.js` | `js/combobox.min.js` | `b4c6a80e8dabc6ee5299f879e0e68ba00409fe941147314f646ac03e3261ec0b` |
| `js/command.min.js` | `js/command.min.js` | `49a46ef5abf30b7b76ac5571b93b8fa595d654bfea867e4540d8feb9330d9af4` |
| `js/drawer.min.js` | `js/drawer.min.js` | `cf5bbe64084c88e3106f7313ac38b50d043cfa9c174c92a5722c6bc2776d2425` |
| `js/dropdown-menu.min.js` | `js/dropdown-menu.min.js` | `d21673913220c08a7da9c61d325674f748f10a5c5b90a94fbfb736784339060d` |
| `js/input-otp.min.js` | `js/input-otp.min.js` | `86d1f5430e082835b7f2751c7850417e971c516f7c4d6e915e5eebfb3b9c8a95` |
| `js/popover.min.js` | `js/popover.min.js` | `6c1e1b23dae34558ccf41a58eaaf0d997cb7da496d05db2fef571d0507ab5ebf` |
| `js/range.min.js` | `js/range.min.js` | `ada8b3f84a80fc1e9c1c923dc4f77f71092ac35637cae03ca7eba1eef36323a9` |
| `js/select.min.js` | `js/select.min.js` | `26e5fdc730308174291e2e715a19512e466df8980a7e3c7d15295b73949ec210` |
| `js/sidebar.min.js` | `js/sidebar.min.js` | `c62cf5d7294c1b37f75112c2d1203d32149ece2d633605838ab639955e60fef3` |
| `js/tabs.min.js` | `js/tabs.min.js` | `aa58273c389fe6fa05cef2da7185f39b9de9fcc4686e33a3b817b900776269e7` |
| `js/toast.min.js` | `js/toast.min.js` | `7d6cd6f41c6a5d90ba14a204787ec6a29e116aa8410e8e34e70da12005c65b4a` |
| `js/oxblade-basecoat.min.js` | Bowerbird SI (MIT) | CSP-clean `data-bc-*` event delegation helper |
