# Changelog

All notable changes to this package. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow the package standards'
versioning rules: while the version is `0.x`, a minor release may break, a patch never does.

## [Unreleased]

## [0.6.0] - 2026-12-27

Requires `oxblade` 0.9 (was 0.8) and `laravel-rust` 0.7 (was 0.5).

### Changed

- **Breaking:** requires `oxblade` 0.9 (was 0.8) and `laravel-rust` 0.7 (was 0.5).

### Migration from 0.5
Update your dependencies in `Cargo.toml`.
Before:

```toml
[dependencies]
oxblade = "0.8"
laravel-rust = "0.5"
oxblade-basecoat = "0.5"
```

After:

```toml
[dependencies]
oxblade = "0.9"
laravel-rust = "0.7"
oxblade-basecoat = "0.6"
```

## [0.5.0] - 2026-12-23

Requires `oxblade` 0.8 (was 0.7) and `laravel-rust` 0.5 (was 0.4).

### Changed

- **Breaking:** requires `oxblade` 0.8 (was 0.7) and `laravel-rust` 0.5 (was 0.4).

### Added

- A Discord community badge, a "Questions and help" contact in the issue chooser and `SUPPORT.md`.

### Fixed

- The install commands and requirement lines in the README and the guides name the current versions.

### Migration from 0.4

Update your dependencies in `Cargo.toml`.

Before:

```toml
[dependencies]
oxblade = "0.7"
laravel-rust = "0.4"
oxblade-basecoat = "0.4"
```

After:

```toml
[dependencies]
oxblade = "0.8"
laravel-rust = "0.5"
oxblade-basecoat = "0.5"
```

## [0.4.0] - 2026-12-17

Requires `oxblade` 0.7 (was 0.6) and `laravel-rust` 0.4 (was 0.3).

### Changed

- **Breaking:** requires `oxblade` 0.7 (was 0.6) and `laravel-rust` 0.4 (was 0.3).

### Migration from 0.3

Update your dependencies in `Cargo.toml`.

Before:

```toml
[dependencies]
oxblade = "0.6"
laravel-rust = "0.3"
oxblade-basecoat = "0.3"
```

After:

```toml
[dependencies]
oxblade = "0.7"
laravel-rust = "0.4"
oxblade-basecoat = "0.4"
```


## [0.3.0] - 2026-12-11

### Changed

- **Breaking:** Requires `oxblade` 0.6, and with the `laravel` feature, `oxblade-laravel` 0.6 and
  `laravel-rust` 0.3, replacing 0.5.1 and 0.2.

### Migration from 0.2

Update direct dependencies that use the same Blade environment. For a Laravel application that depends
on all three crates:

Before:

```toml
laravel-rust = { version = "0.2", default-features = false }
oxblade = "0.5.1"
oxblade-laravel = "0.5.1"
```

After:

```toml
laravel-rust = { version = "0.3", default-features = false }
oxblade = "0.6"
oxblade-laravel = "0.6"
```

## [0.2.0] - 2026-12-10

### Changed

- **Breaking:** Requires `oxblade` 0.5.1 or later in the 0.5 series and
  `oxblade-laravel` 0.5.1 or later in the 0.5 series for Laravel integration.

### Added

- The command dialog accepts the boolean `manual-filter` prop. It sets
  `data-filter="manual"` on the inner command element for server-ranked results.
  Client substring filtering remains the default.

### Fixed

- Refresh retained command menus, dropdown menus, and tabs after DOM morphs
  (including `characterData` edits), rebind listeners when command or dropdown
  controls are replaced across one or multiple updates, preserve teardown
  markers across all Basecoat controllers without touching foreign elements,
  clear stale markers on history-cached body swaps (`wire:navigate`), and
  add `data-navigate-once` to external script tags.

### Migration from 0.1

Update direct dependencies that use the same Blade environment. For a Laravel
application that depends on both crates:

Before:

```toml
oxblade = "0.3"
oxblade-laravel = "0.3"
```

After:

```toml
oxblade = "0.5.1"
oxblade-laravel = "0.5.1"
```

If you published the assets into your application, republish the companion
JavaScript with `basecoat:publish --force`.

## [0.1.0] - 2026-12-06

### Added

- 80 Blade components covering the full Basecoat UI v1.3.0 set across Actions, Forms, Layout, Navigation, Overlays, Feedback, Data & Media, and Assets & Theme, registered under `<x-basecoat::*>` with exact `<x-bc-*>` short aliases and configurable custom namespaces.
- Nunjucks 3.2.4 structural parity test suite covering all 11 upstream Basecoat macros, automated WAI-ARIA checks across every component, and a CRM/Vue/HTMX/Oxwire/RTL coexistence test suite.
- Pinned Basecoat UI v1.3.0 CSS and JavaScript assets plus a CSP-safe `data-bc-*` companion listener (`oxblade-basecoat.min.js`) with SRI (`sha384`) and CSP nonce support.
- `BasecoatServiceProvider` for Laravel for Rust (`laravel` feature, enabled by default): mounts `/vendor/basecoat/` asset routes, registers `basecoat:publish`, installs `@basecoatStyles`, `@basecoatScripts`, and opt-in `@basecoatThemeScript` directives, and supports standalone `--no-default-features` usage on `oxblade`.
- Documentation suite (`docs/`), `docs/home.toml`, runnable `quickstart` and `laravel` examples, and Markdown-backed cookbook tests.

### Security

- Escaping by default for every scalar prop, structured item string, attribute value, and plain-text slot; post-merge URL validation; strict secondary attribute map allowlisting (rejecting `on*`, `srcdoc`, `formaction`, `data-hx-*`, `data-bc-*`, `data-basecoat-component`, and `data-*-initialized`); component-owned attribute reservation; bounded recursion and item counts (`MAX_DEPTH = 16`, `MAX_ITEMS = 2_000`); and two `libFuzzer` targets (`fuzz_attribute_merge`, `fuzz_component_render`) with 22 committed adversarial seeds replayed in CI.
