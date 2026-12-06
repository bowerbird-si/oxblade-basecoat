# Security

`oxblade-basecoat` escapes inputs by default, allowlists data attributes and URL schemes, eliminates inline JS handlers for CSP, and bounds traversal.

To report a vulnerability privately, follow [SECURITY.md](../SECURITY.md). For the full threat analysis, see [design/threat-model.md](../design/threat-model.md).

## What the server renderer enforces

- **Escaping by default:** Every scalar prop (`title`, `description`, `label`, `placeholder`, `tooltip`, `empty_text`, `code`, `value`), attribute value, and string inside structured props (`:items`, `:tabsets`, `:toasts`, `:menu`) is HTML-escaped.
- **Trusted HTML via slots only:** Because `oxblade`'s Serde prop decoder cannot distinguish `Value::Html` from plain strings, structured data props never emit raw HTML. Pass inline SVG icons (such as `<x-lucide-... />`) or rich markup through Blade slots (`<x-slot:icon>`, `<x-slot:header>`, `<x-slot:footer>`, default slot). When `ComponentContext::plain_text()` is active, slot contents are escaped as well.
- **Strict URL validation:** URL-bearing props and attributes (`href`, `src`, `action`) are validated after attribute merging. Relative paths (`/…`, `./…`, `../…`, `#…`, `?…`) and explicit `http:`, `https:`, `mailto:`, and `tel:` URLs are allowed. `javascript:`, `vbscript:`, `data:`, protocol-relative `//`, backslashes, and ASCII control characters fail rendering with `oxblade::error::ErrorKind::Render`.
- **Allowlisted secondary attribute maps:** Data-driven maps (`:main-attrs`, `:trigger-attrs`, `:popover-attrs`, `:menu-attrs`, `:input-attrs`, `:listbox-attrs`, `:hidden-input-attrs`, `:dialog-attrs`, `:header-attrs`, `:body-attrs`, `:footer-attrs`, `:tablist-attrs`, `:tab-attrs`, `:panel-attrs`, `:sidebar-attrs`, `:content-attrs`, `:attrs`) allow only safe structural/form attributes plus `aria-*` and plain `data-*` attributes. Component-owned relationship and behavior attributes (`id`, `aria-controls`, `aria-labelledby`, `aria-describedby`, `role`, `type`, `data-popover`, `data-format`, `data-close-on-select`, `data-auto-highlight`, `data-bc-*`) are reserved and discarded when supplied on elements that own them; all `on*` event handlers, `srcdoc`, `formaction`, `data-hx-*` HTMX directives, `data-bc-*` companion hooks, `data-basecoat-component`, and `data-*-initialized` runtime markers are rejected by the allowlist.
- **No inline event handlers from structured data or component macros:** Dialog triggers, dialog close buttons, backdrop dismissal, and theme switching use `data-bc-*` attributes handled by `oxblade-basecoat.min.js`. Structured `action.onclick` and `cancel.onclick` fields in toast maps are ignored.
- **CSP nonces and SRI:** `@basecoatStyles`, `@basecoatScripts`, and their component tags emit `integrity="sha384-..."` on external `<link>` and `<script>` assets when enabled, and all three asset helpers (including the inline `@basecoatThemeScript` / `<x-basecoat::theme-script />`) attach `nonce="..."` when `laravel::view::csp_nonce()` is set.
- **Bounds and limits:** Recursive item trees enforce `MAX_DEPTH = 16` and `MAX_ITEMS = 2_000` (`ErrorKind::Limit`), and all output respects `oxblade`'s render byte budget.

## What your application must still do

- **Client-side Basecoat JavaScript APIs:** The guarantees above cover server-side rendering in Rust. Basecoat's browser-side JavaScript API (for example dispatching `CustomEvent('basecoat:toast', ...)` from your own frontend code) independently accepts raw HTML strings, icons, and URLs in the browser. Sanitize or treat untrusted client-side values as text before passing them to Basecoat's JS APIs.
- **Template-authored attributes:** Attributes written directly on component tags in trusted Blade templates (such as Vue `@click` or `::class`, Alpine `x-on:*`, HTMX `hx-*`, Oxwire `wire:*`) are forwarded by design. Never interpolate untrusted user input into template-authored event handler attributes.
- **Content Security Policy:** Configure `script-src 'nonce-...'` in your HTTP middleware and supply the per-request nonce to `laravel::view::csp_nonce()`.

## Verification

Two `libFuzzer` targets (`fuzz_attribute_merge` and `fuzz_component_render`) with 22 committed adversarial seeds live in `fuzz/` and replay in CI via `tests/fuzz_corpus.rs`.

## Next steps

- [Assets and theming](assets-and-theming.md) — enable CSP nonces and SRI hashes on Basecoat styles and scripts.
- [Migrating from Basecoat](migrating-from-basecoat.md) — replace inline `onclick` triggers and raw HTML props with `data-bc-*` and slots.
- [Troubleshooting](troubleshooting.md) — `Error` lookup table for `UnsafeUrl`, `DisallowedAttribute`, `InvalidId`, and `LimitExceeded`.
