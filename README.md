# oxblade-basecoat

<!-- kit:badges -->
[![CI](https://img.shields.io/github/actions/workflow/status/bowerbird-si/oxblade-basecoat/ci.yml?branch=main&style=flat&logo=githubactions&logoColor=white&label=CI)](https://github.com/bowerbird-si/oxblade-basecoat/actions/workflows/ci.yml) [![status: pre-release](https://img.shields.io/badge/status-pre--release-orange?style=flat)](#status-and-licence) [![docs](https://img.shields.io/badge/docs-guide-blue?style=flat&logo=readthedocs)](docs/index.md) [![MSRV 1.99](https://img.shields.io/badge/MSRV-1.99-blue?style=flat&logo=rust)](#compatibility) [![Licence: MIT](https://img.shields.io/badge/licence-MIT-blue?style=flat)](LICENSE)
<!-- /kit:badges -->

Blade components for Basecoat UI on oxblade and Laravel for Rust. Community package, not affiliated with Laravel.

**Status:** in development, not released yet.

## Quick start

```toml
[dependencies]
oxblade-basecoat = { git = "https://github.com/bowerbird-si/oxblade-basecoat" }
```

```rust
//! Quick start: the README shows this program, and CI builds and runs it.

fn main() {
    println!("oxblade-basecoat {}", oxblade_basecoat::version());
}
```

The same program is [`crates/oxblade-basecoat/examples/quickstart.rs`](crates/oxblade-basecoat/examples/quickstart.rs);
CI builds and runs it.

## Installation and configuration

See the [guide](docs/index.md).

## Compatibility

<!-- kit:compatibility -->
| Crate | Framework | MSRV |
| --- | --- | --- |
| `oxblade-basecoat` | `laravel-rust` 0.2 | 1.99 |
<!-- /kit:compatibility -->

<!-- kit:counts -->
61 tests · 2 fuzz targets (counted by `kit readme`)
<!-- /kit:counts -->

<!-- kit:related -->
## Related packages

- [`oxblade`](https://github.com/bowerbird-si/oxblade) ([docs](https://oss.bowerbird.si/oxblade/)): core Blade template engine rendering Basecoat components.
- [`oxblade-icons`](https://github.com/bowerbird-si/oxblade-icons) ([docs](https://oss.bowerbird.si/oxblade-icons/)): inline SVG icons for Basecoat buttons, alerts, and navigation.
- [`oxblade-adminlte`](https://github.com/bowerbird-si/oxblade-adminlte) ([docs](https://oss.bowerbird.si/oxblade-adminlte/)): adminLTE dashboard layouts and menus for oxblade.
<!-- /kit:related -->

## Contributing

Issues and pull requests are welcome, of any size: bug reports, failing test cases, docs fixes, new
features. Contributions written with AI coding agents are welcome too; please say what you checked. Run
`scripts/kit ci` before opening a pull request, and see [CONTRIBUTING.md](CONTRIBUTING.md). If you aren't
sure, open an issue first.

## Credits

Built for Laravel for Rust.

## Status and licence

Maintenance status: active. MIT licensed, see [LICENSE](LICENSE).

Community package, not affiliated with Laravel.
