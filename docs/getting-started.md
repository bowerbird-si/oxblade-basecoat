# Getting started

Install `oxblade-basecoat`, register its 80 Basecoat UI v1.3.0 components on `oxblade` or Laravel for Rust, and render your first page.

## Prerequisites

- Rust 1.99 or later (edition 2024).
- `oxblade` `0.6`.
- For Laravel integration: `laravel-rust` `0.3` and `oxblade-laravel` `0.6` (enabled by default through the `laravel` Cargo feature).

## Install

Add `oxblade` and `oxblade-basecoat` to `Cargo.toml`:

```toml
[dependencies]
oxblade = "0.6"
oxblade-basecoat = "0.3"
```

If you use standalone `oxblade` without Laravel for Rust, turn off default features:

```toml
[dependencies]
oxblade = "0.6"
oxblade-basecoat = { version = "0.3", default-features = false }
```

## Minimal standalone example

Call `oxblade_basecoat::register` on an `EnvironmentBuilder`. Both canonical `<x-basecoat::*>` tags and short `<x-bc-*>` aliases are enabled by default:

```rust
use oxblade::{engine::Environment, loader::MemoryLoader};

fn main() -> oxblade::error::Result<()> {
    let blade = oxblade_basecoat::register(Environment::builder(MemoryLoader::new()))?.build();
    let html = blade.render_str(
        r#"
@basecoatStyles
<x-basecoat::card>
    <x-basecoat::card.header title="Project status" />
    <x-basecoat::card.content>
        <x-basecoat::badge>Ready</x-basecoat::badge>
        <x-basecoat::button data-bc-dialog-open="details">View details</x-basecoat::button>
    </x-basecoat::card.content>
</x-basecoat::card>
<x-basecoat::dialog id="details" title="Project details">
    <p>The project is ready for review.</p>
    <x-slot:footer>
        <x-basecoat::button data-bc-dialog-close="true">Close</x-basecoat::button>
    </x-slot:footer>
</x-basecoat::dialog>
@basecoatScripts
"#,
        Default::default(),
    )?;
    println!("{html}");
    Ok(())
}
```

This example lives in [`crates/oxblade-basecoat/examples/quickstart.rs`](../crates/oxblade-basecoat/examples/quickstart.rs) and runs in CI.

## Laravel for Rust setup

Register `BasecoatServiceProvider` beside `BladeServiceProvider`:

```rust
use laravel::Application;
use oxblade_basecoat::BasecoatServiceProvider;
use oxblade_laravel::{BladeEngine, BladeServiceProvider};

#[tokio::main(flavor = "current_thread")]
async fn main() -> laravel::Result<()> {
    let app = Application::configure()
        .with_providers(|providers| {
            providers.add(BladeServiceProvider::new(|_| BladeEngine::new()));
            providers.add(BasecoatServiceProvider);
        })
        .create();
    app.boot().await
}
```

The provider:

1. Registers all 80 components and the `@basecoatStyles`, `@basecoatScripts`, and `@basecoatThemeScript` directives through `oxblade_laravel::try_register_blade_extensions`.
2. Serves the pinned Basecoat v1.3.0 CSS, JavaScript, and CSP-safe companion script at `/vendor/basecoat/...`.
3. Registers the `basecoat:publish` command so you can copy assets into `public/vendor/basecoat/`.

## Customizing prefixes and namespaces

Use `register_with` and `Options` (or `BasecoatConfig` in Laravel) to change tag spellings:

```rust
use oxblade::{engine::Environment, loader::MemoryLoader};
use oxblade_basecoat::Options;

let options = Options::new()
    .namespace("ui")
    .prefix(Some("bc"))
    .tag_namespace(Some("bc"))
    .asset_base_url("/assets/basecoat");

let blade = oxblade_basecoat::register_with(
    Environment::builder(MemoryLoader::new()),
    &options,
)?
.build();
```

- Canonical `<x-basecoat::button>` tags stay registered so packages never collide with application-owned `<x-button>` components.
- Setting `.namespace("ui")` adds exact aliases such as `<x-ui::button>`.
- Setting `.prefix(Some("bc"))` adds exact aliases such as `<x-bc-button>`. Pass `None` to disable short aliases.
- Setting `.tag_namespace(Some("bc"))` enables `<bc:button>` tags and requires `.prefix(Some(...))` to be enabled; passing `.prefix(None)` alongside `.tag_namespace(Some(...))` returns `oxblade::error::ErrorKind::Render`.

## Attribute forwarding and slots

Every component consumes its own props (`variant`, `size`, `id`, `items`, and so on) and merges all remaining attributes onto the primary element using Blade's `$attributes` rules:

- `class` appends after Basecoat's base classes (`class="btn w-full"`).
- `style` appends cleanly.
- Caller attributes such as `type`, `disabled`, `aria-*`, `data-*`, `hx-*`, `wire:*`, `v-model`, `@click`, and literal Vue `::class` forward verbatim with HTML attribute escaping.
- Named slots (for example `<x-slot:icon>`, `<x-slot:header>`, `<x-slot:footer>`) accept nested Blade markup and inline SVG components such as [oxblade-icons](https://oss.bowerbird.si/oxblade-icons/).

## Next steps

- [Migrating from Basecoat](migrating-from-basecoat.md) — move plain Basecoat HTML and Nunjucks macros to Blade components.
- [Assets and theming](assets-and-theming.md) — serve pinned assets with SRI/CSP nonces, Tailwind CSS v4, and dark mode.
- [Actions](actions.md) and [Forms](forms.md) — start browsing the component guides.
- [Cookbook](cookbook.md) — build complete settings forms, data tables, and command palettes.
- [Security](security.md) and [Troubleshooting](troubleshooting.md) — review escaping rules and look up `Error` variants.
