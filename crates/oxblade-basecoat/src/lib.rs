//! Blade components for Basecoat UI on oxblade and Laravel for Rust. Community package, not affiliated with Laravel.
//!
//! ```
//! assert_eq!(oxblade_basecoat::version(), env!("CARGO_PKG_VERSION"));
//! ```
#![forbid(unsafe_code)]
#![deny(missing_docs)]

/// The version of this crate.
///
/// ```
/// assert!(!oxblade_basecoat::version().is_empty());
/// ```
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_eq!(super::version(), env!("CARGO_PKG_VERSION"));
    }
}

pub mod assets;
mod components;
mod error;
pub mod html;
pub mod icons;
#[cfg(feature = "laravel")]
pub mod laravel;
mod options;

use std::sync::Arc;

use oxblade::{
    engine::EnvironmentBuilder, error::Result, loader::Loader, render::components::ComponentRegistration,
};

pub use error::Error;
#[cfg(feature = "laravel")]
pub use laravel::{BasecoatConfig, BasecoatServiceProvider};
pub use options::Options;

/// Return the finite set of canonical Basecoat registrations linked by this crate.
///
/// ```
/// assert!(oxblade_basecoat::components().iter().any(|c| c.name == "basecoat::button"));
/// ```
pub fn components() -> Vec<ComponentRegistration> {
    components::registrations()
}

/// Register canonical Basecoat tags and their short `bc` aliases.
///
/// ```
/// use oxblade::{engine::Environment, loader::MemoryLoader};
/// let builder = Environment::builder(MemoryLoader::new());
/// assert!(oxblade_basecoat::register(builder).is_ok());
/// ```
pub fn register<L: Loader>(builder: EnvironmentBuilder<L>) -> Result<EnvironmentBuilder<L>> {
    register_with(builder, &Options::default())
}

/// Register canonical Basecoat tags and exact aliases configured by `options`.
///
/// Returns an error if bare tags are requested without short aliases, or if oxblade
/// rejects the tag namespace.
///
/// ```
/// use oxblade::{engine::Environment, loader::MemoryLoader};
/// use oxblade_basecoat::{Options, register_with};
/// let builder = Environment::builder(MemoryLoader::new());
/// assert!(register_with(builder, &Options::new().tag_namespace(Some("bc"))).is_ok());
/// ```
pub fn register_with<L: Loader>(
    mut builder: EnvironmentBuilder<L>,
    options: &Options,
) -> Result<EnvironmentBuilder<L>> {
    if let Some(namespace) = &options.tag_namespace {
        let prefix = options.prefix.as_deref().ok_or(Error::InvalidConfig(
            "a Basecoat tag namespace requires a short alias prefix",
        ))?;
        builder = builder.tag_namespace(namespace, prefix)?;
    }
    let registrations = components();
    builder = builder.components(registrations.iter().copied());
    for component in registrations {
        let Some(short) = component.name.strip_prefix("basecoat::") else {
            return Err(Error::InvalidConfig("expected a canonical Basecoat component name").into());
        };
        if options.namespace != "basecoat" {
            builder = builder.alias_component(component.name, format!("{}::{short}", options.namespace));
        }
        if let Some(prefix) = &options.prefix {
            builder = builder.alias_component(component.name, format!("{prefix}-{short}"));
        }
    }
    let runtime = Arc::new(assets::AssetRuntime(options.clone()));
    components::asset_directives(builder.component_service(runtime.clone()), runtime)
}
