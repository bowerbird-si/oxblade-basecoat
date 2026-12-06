//! Configure a Laravel application with Basecoat asset routes and Blade extensions.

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
