# oxblade-basecoat

<!-- kit:badges -->
[![CI](https://img.shields.io/github/actions/workflow/status/bowerbird-si/oxblade-basecoat/ci.yml?branch=main&style=flat&logo=githubactions&logoColor=white&label=CI)](https://github.com/bowerbird-si/oxblade-basecoat/actions/workflows/ci.yml) [![status: alpha](https://img.shields.io/badge/status-alpha-orange?style=flat)](#status-and-licence) [![crates.io](https://img.shields.io/crates/v/oxblade-basecoat?style=flat&logo=rust&label=crates.io)](https://crates.io/crates/oxblade-basecoat) [![docs.rs](https://img.shields.io/docsrs/oxblade-basecoat?style=flat&logo=docsdotrs&label=docs.rs)](https://docs.rs/oxblade-basecoat) [![MSRV 1.99](https://img.shields.io/badge/MSRV-1.99-blue?style=flat&logo=rust)](#compatibility) [![Licence: MIT](https://img.shields.io/badge/licence-MIT-blue?style=flat)](LICENSE) [![Discord](https://img.shields.io/badge/community-Discord-5865F2?style=flat&logo=discord)](https://bowerbird.si/community)
<!-- /kit:badges -->

Blade components and pinned assets for [Basecoat UI](https://github.com/hunvreus/basecoat) v1.3.0 on [oxblade](https://oss.bowerbird.si/oxblade/) and Laravel for Rust. Basecoat brings shadcn/ui styling and semantics to plain HTML, Tailwind CSS, and small vanilla JavaScript controllers without React.

## Quick start

```toml
[dependencies]
oxblade = "0.8"
oxblade-basecoat = "0.5"
```

```rust
//! Render a Basecoat card and dialog with standalone oxblade.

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

The same program is [`crates/oxblade-basecoat/examples/quickstart.rs`](crates/oxblade-basecoat/examples/quickstart.rs); CI builds and runs it.

## Installation and configuration

In a Laravel for Rust application, register `BasecoatServiceProvider` alongside `BladeServiceProvider` to mount `/vendor/basecoat/` asset routes, register `basecoat:publish`, and install all 80 components and directives automatically (see [`crates/oxblade-basecoat/examples/laravel.rs`](crates/oxblade-basecoat/examples/laravel.rs)):

```rust
use laravel::Application;
use oxblade_basecoat::BasecoatServiceProvider;
use oxblade_laravel::{BladeEngine, BladeServiceProvider};

let app = Application::configure()
    .with_providers(|providers| {
        providers.add(BladeServiceProvider::new(|_| BladeEngine::new()));
        providers.add(BasecoatServiceProvider);
    })
    .create();
```

Disable default features (`default-features = false`) to use `oxblade-basecoat` with standalone `oxblade` and no Laravel dependency. See the [guide](docs/index.md) for component references, direct Tailwind CSS v4 setup, dark mode, and cookbook recipes.

## Compatibility

`oxblade-basecoat` 0.5 requires `oxblade` 0.8 and, when using Laravel integration,
`oxblade-laravel` 0.8 and `laravel-rust` 0.5.

<!-- kit:compatibility -->
| Crate | Framework | Lowest supported | Latest tested | MSRV |
| --- | --- | --- | --- | --- |
| `oxblade-basecoat` | `laravel-rust` 0.5 | 0.5.0 | 0.5.0 | 1.99 |
<!-- /kit:compatibility -->

<!-- kit:counts -->
79 tests · 2 fuzz targets (counted by `kit readme`)
<!-- /kit:counts -->

<!-- kit:related -->
## Related packages

- [`oxblade`](https://github.com/bowerbird-si/oxblade) ([docs](https://oss.bowerbird.si/oxblade/)): core Blade template engine rendering Basecoat components.
- [`oxblade-icons`](https://github.com/bowerbird-si/oxblade-icons) ([docs](https://oss.bowerbird.si/oxblade-icons/)): inline SVG icons for Basecoat buttons, alerts, and navigation.
- [`oxblade-adminlte`](https://github.com/bowerbird-si/oxblade-adminlte) ([docs](https://oss.bowerbird.si/oxblade-adminlte/)): adminLTE dashboard layouts and menus for oxblade.
<!-- /kit:related -->

## Contributing

Issues and pull requests are welcome, of any size: bug reports, failing test cases, docs fixes, and new features. Contributions written with AI coding agents are welcome too; please say what you checked. Run `scripts/kit ci` before opening a pull request, and see [CONTRIBUTING.md](CONTRIBUTING.md). If you aren't sure, open an issue first.

## Credits

Component HTML structures, CSS, and JavaScript runtime are based on [Basecoat UI](https://github.com/hunvreus/basecoat) v1.3.0 (MIT). See [NOTICE](NOTICE) for third-party licence texts, including Basecoat UI, Tailwind CSS, and the Lucide/Feather SVG data URIs embedded in Basecoat's stylesheet.

## Status and licence

Maintenance status: active. MIT licensed, see [LICENSE](LICENSE).

Community package, not affiliated with Laravel.
