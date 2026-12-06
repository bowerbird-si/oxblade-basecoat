# Threat model: oxblade-basecoat

Last updated: 2026-12-06

## Scope and trust boundaries

`oxblade-basecoat` renders HTML components on the server inside `oxblade` and serves static Basecoat UI CSS/JS assets through `laravel-rust`.

### Trust boundaries

1. **Template authors (trusted):** Write Blade templates containing component tags, static attributes (including frontend bindings such as Vue `::class` / `@click` / `v-model`, Alpine `x-*`, HTMX `hx-*`, Oxwire `wire:*`), and nested child markup in slots.
2. **Application data passed to templates (untrusted):** Strings, numbers, booleans, URLs, and nested maps/lists (`:items`, `:tabsets`, `:toasts`, `:main-attrs`, `:trigger-attrs`, dynamic prop expressions like `:title="$input"`, `:href="$url"`).
3. **Browser runtime (client-side):** Basecoat v1.3.0 JavaScript (`all.min.js`, component scripts) and `oxblade-basecoat.min.js` executing under the application's Content Security Policy (CSP).
4. **Asset publishing target (filesystem):** Destination directory passed to `basecoat:publish`.

### Explicit boundary on client-side Basecoat JS

This threat model's HTML-escaping and URL-validation guarantees apply to **server-side rendering performed by `oxblade-basecoat`**. Basecoat's client-side JavaScript event API (such as dispatching `CustomEvent('basecoat:toast', { detail: { config: { ... } } })` from browser code) independently accepts raw HTML strings, custom SVG icons, action URLs, and callback strings in the browser. Applications calling Basecoat's client-side JS APIs must treat untrusted data safely in JavaScript.

## Threats and mitigations

### T1: Cross-Site Scripting (XSS) via props, text nodes, or structured data items
- **Vector:** Attacker supplies `<script>alert(1)</script>`, `"><img src=x onerror=alert(1)>`, or SVG markup in a dynamic prop (`title`, `description`, `label`, `placeholder`, `tooltip`, `empty_text`) or inside `:items`, `:tabsets`, or `:toasts`.
- **Mitigation:**
  - Every scalar prop, text node, and structured item string is HTML-escaped via `oxblade::encode::e`.
  - Structured prop strings are **never** emitted as raw HTML (`oxblade`'s Serde prop decoder cannot distinguish `Value::Html` from `Value::Str`, so all structured strings are treated as untrusted text).
  - Trusted markup (such as inline SVG icons from `oxblade-icons`) enters only through rendered Blade slots (`<x-slot:icon>`, default slot), where `oxblade` escapes `{{ ... }}` expressions while preserving template-authored tags.
  - When `ComponentContext::plain_text()` is true, rendered slot text is HTML-escaped before insertion into HTML markup.

### T2: Attribute injection and event-handler smuggling via data-driven attribute maps
- **Vector:** Untrusted data supplied to `:main-attrs`, `:trigger-attrs`, `:popover-attrs`, `:menu-attrs`, `:input-attrs`, `:listbox-attrs`, `:hidden-input-attrs`, `:dialog-attrs`, `:header-attrs`, `:body-attrs`, `:footer-attrs`, `:tablist-attrs`, `:tab-attrs`, `:panel-attrs`, `:sidebar-attrs`, `:nav-attrs`, `:content-attrs`, or `:attrs` attempts to inject `onclick`, `onerror`, `onfocus`, `srcdoc`, `formaction`, duplicate attributes, or malformed attribute names containing whitespace, quotes, `=`, `/`, `<`, or `>`.
- **Mitigation:**
  - Every attribute name is validated against the HTML5 attribute-name rule (non-empty; no ASCII control chars, whitespace, `/`, `=`, `"`, `'`, `<`, `>`).
  - Data-driven secondary attribute maps enforce an explicit safe attribute allowlist (standard structural/form/accessibility attributes plus `data-*` and `aria-*`) and unconditionally reject all `on*` event handlers, `srcdoc`, and `formaction`.
  - Structured toast `action.onclick` / `cancel.onclick` fields from upstream Basecoat macros are ignored/rejected rather than emitted.
  - Duplicate attributes are prevented by single-map merging before serialization.

### T3: Unsafe URL schemes (`javascript:`, `vbscript:`, `data:`, protocol-relative `//`)
- **Vector:** Attacker supplies `javascript:alert(1)`, `JaVaScRiPt:...`, control-character-padded schemes (`\tjavascript:...`), `data:text/html,...`, or protocol-relative `//evil.example` in `href`, `src`, or `action` props, item URLs, or merged secondary attribute maps.
- **Mitigation:**
  - URL validation runs **after** attribute merging against the effective trimmed value.
  - Only relative paths (`/…` excluding `//`, `./…`, `../…`, `#…`, `?…`) and explicit `http:`, `https:`, `mailto:`, and `tel:` schemes (case-insensitive, with no ASCII control characters) are allowed.
  - Disallowed URLs fail rendering with `ErrorKind::Render` (or omit unsafe attribute where specified by safe-drop rules), never emitting executable schemes.

### T4: Content Security Policy (CSP) bypass / `'unsafe-inline'` requirement
- **Vector:** Upstream Basecoat macros emit inline `onclick` and `onpointerdown` attributes for dialog triggers, dialog backdrop closing, and theme switching, which fail under strict `script-src 'nonce-...'` policies and risk ID interpolation bugs.
- **Mitigation:**
  - `oxblade-basecoat` emits **zero** inline `onclick`/`onpointerdown` handlers. Interactive controls use static `data-bc-dialog-open`, `data-bc-dialog-close`, `data-bc-backdrop-close`, and `data-bc-theme-toggle` attributes handled by the external `oxblade-basecoat.min.js` script.
  - `@basecoatScripts`, `<x-basecoat::scripts />`, `@basecoatStyles`, and `<x-basecoat::theme-script />` attach `nonce="..."` from `laravel::view::csp_nonce()` and SRI `integrity="sha384-..."` computed against the served bytes.

### T5: Denial of Service via deeply nested item trees or oversized inputs
- **Vector:** Attacker supplies deeply nested `sidebar` submenus or huge `:items` / `:tabsets` / `:toasts` / attribute maps to exhaust stack or memory.
- **Mitigation:**
  - Recursive renderers enforce `MAX_DEPTH = 16` and `MAX_ITEMS = 2_000` (returning `ErrorKind::Limit` when exceeded).
  - All HTML writes go through `oxblade::extend::Output`, enforcing the engine's render output byte budget.

### T6: Asset publishing path traversal and tampering
- **Vector:** Path traversal (`..`, symlinks, null bytes) in `basecoat:publish` target paths or asset filenames.
- **Mitigation:**
  - Only the fixed compile-time allowlist of pinned asset paths is embedded and written; filenames are never accepted from untrusted input.
  - `basecoat:publish` validates destination directories, refuses to overwrite existing files without `--force`, and writes via safe relative subpaths only.

## Verification plan

- Unit and integration tests covering XSS payloads, attribute breakout, URL scheme rejection, duplicate attribute rejection, recursion/item limits, CSP nonce/SRI rendering, and plain-text slot escaping.
- `libFuzzer` targets in `fuzz/` (`fuzz_attribute_merge`, `fuzz_component_render`) with committed seed corpora.
- Independent read-only security review by Codex `gpt-6.2-astra` (`xhigh`) prior to `v0.1.0`.
