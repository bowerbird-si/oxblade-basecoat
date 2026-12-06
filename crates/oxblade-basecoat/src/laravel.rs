//! Laravel for Rust asset routes, Blade registration, and Artisan publishing.

use std::{fs, path::PathBuf};

use ::laravel::{
    config::{Config, Env},
    console::{Console, clap},
    container::Registrar,
    context::Context,
    foundation::ServiceProvider,
};
use oxblade_laravel::try_register_blade_extensions;

use crate::{Options, assets, register_with};

/// Application defaults for the Basecoat service provider.
///
/// ```
/// use oxblade_basecoat::BasecoatConfig;
/// let config = BasecoatConfig::default().typeset(true).asset_base_url("/static/basecoat");
/// assert!(config.typeset);
/// ```
#[derive(Clone, Debug)]
pub struct BasecoatConfig {
    /// Blade component naming and alias options. Laravel supplies the asset runtime.
    pub options: Options,
    /// Include the typeset stylesheet by default.
    pub typeset: bool,
    /// Add SRI to external asset tags by default.
    pub integrity: bool,
    /// Override Laravel's generated vendor asset URL prefix.
    pub asset_base_url: Option<String>,
}

impl Default for BasecoatConfig {
    fn default() -> Self {
        let options = Options::default();
        Self {
            typeset: options.typeset,
            integrity: options.integrity,
            options,
            asset_base_url: None,
        }
    }
}

impl BasecoatConfig {
    /// Set component naming and aliases. Set asset defaults with the other builders.
    pub fn options(mut self, options: Options) -> Self {
        self.options = options;
        self
    }

    /// Set the default for the optional typeset stylesheet.
    pub fn typeset(mut self, enabled: bool) -> Self {
        self.typeset = enabled;
        self
    }

    /// Set the default for Subresource Integrity on external tags.
    pub fn integrity(mut self, enabled: bool) -> Self {
        self.integrity = enabled;
        self
    }

    /// Emit assets under this explicit URL prefix instead of Laravel's vendor URL.
    pub fn asset_base_url(mut self, url: impl Into<String>) -> Self {
        self.asset_base_url = Some(url.into());
        self
    }
}

/// Registers Basecoat's Blade extensions, embedded vendor routes, and publish command.
///
/// Add this provider alongside [`oxblade_laravel::BladeServiceProvider`].
///
/// ```
/// use laravel::Application;
/// use oxblade_basecoat::BasecoatServiceProvider;
/// use oxblade_laravel::{BladeEngine, BladeServiceProvider};
/// let _builder = Application::configure().with_providers(|providers| {
///     providers.add(BladeServiceProvider::new(|_| BladeEngine::new()));
///     providers.add(BasecoatServiceProvider);
/// });
/// ```
#[derive(Default)]
pub struct BasecoatServiceProvider;

impl ServiceProvider for BasecoatServiceProvider {
    fn config(&self, config: &mut Config, _: &Env) {
        if config.get::<BasecoatConfig>().is_none() {
            config.set(BasecoatConfig::default());
        }
        try_register_blade_extensions(config, |builder, config| {
            let settings = config.get::<BasecoatConfig>().cloned().unwrap_or_default();
            let published = config.app.public_path("vendor/basecoat");
            let debug = config.app.debug;
            let source = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/resources/assets"));
            let use_vendor_url = settings.asset_base_url.is_none();
            let options = settings
                .options
                .typeset(settings.typeset)
                .integrity(settings.integrity)
                .asset_base_url(
                    settings
                        .asset_base_url
                        .unwrap_or_else(|| "/vendor/basecoat".into()),
                )
                .asset_resolver(move |asset, default_url, integrity| {
                    let url = if use_vendor_url && Context::current().is_some() {
                        ::laravel::url::vendor_asset("basecoat", asset.path)
                    } else {
                        default_url
                    };
                    let override_bytes = if integrity {
                        fs::read(published.join(asset.path))
                            .ok()
                            .or_else(|| debug.then(|| fs::read(source.join(asset.path)).ok()).flatten())
                    } else {
                        None
                    };
                    Ok(assets::ResolvedAsset { url, override_bytes })
                })
                .nonce_resolver(|| Context::current().and_then(|_| ::laravel::view::csp_nonce()));
            register_with(builder, &options)
        });
    }

    fn register(&self, app: &mut Registrar) {
        app.routing()
            .assets("basecoat", ::laravel::embed!("resources/assets"));
        app.commands().add::<PublishCommand>();
    }
}

/// Publish the pinned Basecoat CSS and JavaScript files.
#[derive(clap::Parser)]
#[command(name = "basecoat:publish")]
struct PublishCommand {
    /// Output directory (default: the application's public/vendor/basecoat).
    #[arg(long)]
    path: Option<PathBuf>,
    /// Replace existing assets.
    #[arg(long)]
    force: bool,
}

#[::laravel::console::command]
impl PublishCommand {
    async fn handle(self, console: &mut Console) -> ::laravel::Result<()> {
        let path = self
            .path
            .unwrap_or_else(|| ::laravel::config().app.public_path("vendor/basecoat"));
        let report = assets::publish(&path, self.force).map_err(std::io::Error::other)?;
        console.line(format!(
            "Basecoat assets: {} written, {} skipped",
            report.written, report.skipped
        ));
        Ok(())
    }
}
