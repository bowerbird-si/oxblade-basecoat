# Changelog

All notable changes to this package. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow the package standards'
versioning rules: while the version is `0.x`, a minor release may break, a patch never does.

## [Unreleased]

## [0.1.0] - 2026-12-06

### Added

- 80 Blade components covering the full Basecoat UI v1.3.0 set across Actions, Forms, Layout, Navigation, Overlays, Feedback, Data & Media, and Assets & Theme, registered under `<x-basecoat::*>` with exact `<x-bc-*>` short aliases and configurable custom namespaces.
- Nunjucks 3.2.4 structural parity test suite covering all 11 upstream Basecoat macros, automated WAI-ARIA checks across every component, and a CRM/Vue/HTMX/Oxwire/RTL coexistence test suite.
- Pinned Basecoat UI v1.3.0 CSS and JavaScript assets plus a CSP-safe `data-bc-*` companion listener (`oxblade-basecoat.min.js`) with SRI (`sha384`) and CSP nonce support.
- `BasecoatServiceProvider` for Laravel for Rust (`laravel` feature, enabled by default): mounts `/vendor/basecoat/` asset routes, registers `basecoat:publish`, installs `@basecoatStyles`, `@basecoatScripts`, and opt-in `@basecoatThemeScript` directives, and supports standalone `--no-default-features` usage on `oxblade`.
- Documentation suite (`docs/`), `docs/home.toml`, runnable `quickstart` and `laravel` examples, and Markdown-backed cookbook tests.

### Security

- Escaping by default for every scalar prop, structured item string, attribute value, and plain-text slot; post-merge URL validation; strict secondary attribute map allowlisting (rejecting `on*`, `srcdoc`, `formaction`, `data-hx-*`, `data-bc-*`, `data-basecoat-component`, and `data-*-initialized`); component-owned attribute reservation; bounded recursion and item counts (`MAX_DEPTH = 16`, `MAX_ITEMS = 2_000`); and two `libFuzzer` targets (`fuzz_attribute_merge`, `fuzz_component_render`) with 22 committed adversarial seeds replayed in CI.
