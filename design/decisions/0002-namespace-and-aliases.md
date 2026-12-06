# 0002: Qualified component names and exact aliases

Date: 2026-12-06
Status: Accepted

## Context

`oxblade`'s `#[oxblade::component("name")]` macro submits each component registration into process-wide `inventory`. Declaring unprefixed names such as `"button"`, `"card"`, or `"input"` would collide with application-owned components whenever an app registers `oxblade::components()`.

At the same time, callers want both the canonical Laravel package namespace (`<x-basecoat::button>`) and an optional short prefix (`<x-bc-button>`), while retaining typed prop deserialization, automatic prop consumption, and `oxblade::check` static template checking. Using `component_prefix` instead of aliases bypasses typed prop consumption and defers checking to the runtime callback.

## Decision

1. Every component declares its canonical qualified name via `#[oxblade::component("basecoat::<name>")]` and is collected in `oxblade_basecoat::components()`.
2. `register` / `register_with` registers `components()` once on the `EnvironmentBuilder`.
3. Short prefixes (default `"bc"` -> `<x-bc-button>`) and custom namespaces (`Options::namespace("ui")` -> `<x-ui::button>`) are registered via `builder.alias_component("basecoat::<name>", alias)` for every component in the finite inventory.
4. Opt-in `Options::tag_namespace(Some("bc"))` calls `builder.tag_namespace("bc", "bc")?` and requires matching short aliases to be enabled.

## Consequences

- Application-owned `<x-button>` and `<x-card>` components never collide with `oxblade-basecoat`.
- Every enabled spelling (`<x-basecoat::button>`, `<x-bc-button>`, `<x-ui::button>`, `<bc:button>`) shares one typed constructor, one prop-consumption path, and full `oxblade::check` validation.
- Component names are finite and explicit, making documentation, parity tests, and semver checks straightforward.
