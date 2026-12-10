//! Pinned asset, publishing, Blade, and Laravel integration tests.

#![allow(clippy::unwrap_used)]

use std::{collections::BTreeSet, fs, path::Path};

#[path = "support/html.rs"]
mod html;

use oxblade::{engine::Environment, loader::MemoryLoader, value::ValueMap};
use oxblade_basecoat::{Options, assets, register_with};
use sha2::{Digest, Sha256};

const CSS: &str = "css/basecoat.cdn.min.css";
const TYPESET: &str = "css/typeset.cdn.min.css";
const BUNDLE: &str = "js/all.min.js";
const COMPANION: &str = "js/oxblade-basecoat.min.js";

#[test]
fn pinned_upstream_assets_match_the_spec() {
    let spec = include_str!("../../../design/SPEC.md");
    let mut verified = BTreeSet::new();
    for row in spec.lines().filter(|line| line.starts_with("| `")) {
        let mut fields = row.split('|').skip(1).map(|field| field.trim().trim_matches('`'));
        let path = fields.next().unwrap();
        fields.next(); // Upstream path
        let sha256 = fields.next().unwrap();
        if sha256.len() != 64 || !sha256.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            continue;
        }
        let asset = assets::get(path).unwrap();
        assert_eq!(format!("{:x}", Sha256::digest(asset.bytes)), sha256, "{path}");
        assert!(verified.insert(path), "duplicate checksum for {path}");
    }
    assert_eq!(verified.len(), 20);
    assert_eq!(assets::all().len(), 22);
    assert_eq!(
        assets::all()
            .iter()
            .filter(|file| !verified.contains(file.path))
            .map(|file| file.path)
            .collect::<BTreeSet<_>>(),
        BTreeSet::from(["js/oxblade-basecoat.js", COMPANION])
    );
    assert!(assets::get("js/../all.min.js").is_none());
}

#[test]
fn both_companion_assets_guard_show_modal_for_already_open_dialogs() {
    for (path, guarded_call) in [
        ("js/oxblade-basecoat.js", "!dialog.open) dialog.showModal()"),
        (COMPANION, "!t.open&&t.showModal()"),
    ] {
        let source = std::str::from_utf8(assets::get(path).unwrap().bytes).unwrap();
        assert!(source.contains(guarded_call), "{path}: missing open-state guard");
        assert_eq!(source.matches(".showModal(").count(), 1, "{path}");
    }
}

#[test]
fn default_components_and_directives_match() {
    let blade = register_with(Environment::builder(MemoryLoader::new()), &Options::default())
        .unwrap()
        .build();
    let component = blade
        .render_str("<x-basecoat::styles /><x-basecoat::scripts />", ValueMap::new())
        .unwrap();
    let directive = blade
        .render_str("@basecoatStyles\n@basecoatScripts", ValueMap::new())
        .unwrap();
    assert_eq!(component, directive);
    let parsed = html::parse(&component).unwrap();
    let tags: Vec<_> = parsed.elements().skip(1).collect();
    assert_eq!(tags.len(), 3);
    for (tag, path) in tags.into_iter().zip([CSS, BUNDLE, COMPANION]) {
        let asset = assets::get(path).unwrap();
        let uri = format!("/vendor/basecoat/{path}");
        let sri = assets::sri_sha384(asset.bytes);
        if path == CSS {
            assert_eq!(tag.tag, "link");
            assert_eq!(tag.attr("rel"), Some("stylesheet"));
            assert_eq!(tag.attr("href"), Some(uri.as_str()));
        } else {
            assert_eq!(tag.tag, "script");
            assert_eq!(tag.attr("src"), Some(uri.as_str()));
            assert!(tag.attr("defer").is_some());
            assert!(tag.attr("data-navigate-once").is_some());
        }
        assert_eq!(tag.attr("integrity"), Some(sri.as_str()));
        assert!(tag.attr("nonce").is_none());
    }
}

#[test]
fn custom_modules_typeset_integrity_and_nonce() {
    let options = Options::new()
        .asset_base_url("https://assets.example.test/basecoat/")
        .integrity(false)
        .nonce_resolver(|| Some("runtime".into()));
    let blade = register_with(Environment::builder(MemoryLoader::new()), &options)
        .unwrap()
        .build();
    let render = |template| blade.render_str(template, ValueMap::new()).unwrap();
    let component = render(
        r#"<x-basecoat::styles :typeset="true" :integrity="true" nonce="style"/><x-basecoat::scripts :modules="['tabs', 'popover']" chart nonce="script"/><x-basecoat::theme-script nonce="theme"/>"#,
    );
    let directive = render(
        r#"@basecoatStyles(typeset: true, integrity: true, nonce: 'style')@basecoatScripts(modules: ['tabs', 'popover'], chart: true, nonce: 'script')@basecoatThemeScript('theme')"#,
    );
    assert_eq!(component, directive);

    let parsed = html::parse(&component).unwrap();
    let tags: Vec<_> = parsed.elements().skip(1).collect();
    let paths = [
        CSS,
        TYPESET,
        "js/basecoat.min.js",
        "js/tabs.min.js",
        "js/popover.min.js",
        COMPANION,
        "js/chart.min.js",
    ];
    assert_eq!(tags.len(), paths.len() + 1);
    for (tag, path) in tags.iter().zip(paths) {
        let url = format!("https://assets.example.test/basecoat/{path}");
        if path.starts_with("css/") {
            assert_eq!(tag.attr("href"), Some(url.as_str()));
            assert_eq!(tag.attr("nonce"), Some("style"));
            let sri = assets::sri_sha384(assets::get(path).unwrap().bytes);
            assert_eq!(tag.attr("integrity"), Some(sri.as_str()));
            assert_eq!(tag.attr("crossorigin"), Some("anonymous"));
        } else {
            assert_eq!(tag.attr("src"), Some(url.as_str()));
            assert!(tag.attr("data-navigate-once").is_some());
            assert_eq!(tag.attr("nonce"), Some("script"));
            assert!(tag.attr("integrity").is_none());
        }
    }
    assert!(component.contains("localStorage.getItem('themeMode')"));
    assert!(component.contains("(prefers-color-scheme:dark)"));
    assert!(component.contains("document.documentElement.classList.add('dark')"));
    assert_eq!(tags.last().unwrap().attr("nonce"), Some("theme"));
    assert!(render("@basecoatThemeScript").contains("<script nonce=\"runtime\">"));
    assert!(render("<x-basecoat::theme-script />").contains("<script nonce=\"runtime\">"));
    assert!(render("@basecoatStyles").contains("nonce=\"runtime\""));
    assert!(render("@basecoatScripts(chart: true)").contains("js/chart.min.js"));
    assert!(
        render("@basecoatThemeScript(nonce: 'x\" onclick=\"test')")
            .contains("nonce=\"x&quot; onclick=&quot;test\"")
    );
}

#[test]
fn invalid_module_names_and_urls_fail_to_render() {
    let blade = oxblade_basecoat::register(Environment::builder(MemoryLoader::new()))
        .unwrap()
        .build();
    for template in [
        "<x-basecoat::scripts :modules=\"['../tabs']\" />",
        "@basecoatScripts(modules: ['../tabs'])",
    ] {
        let error = blade.render_str(template, ValueMap::new()).unwrap_err();
        assert!(error.to_string().contains("unknown Basecoat script module"));
    }
    assert!(assets::styles_html("javascript:alert(1)", false, true, None, None).is_err());
    let options = Options::new().asset_resolver(|_, _, _| {
        Ok(assets::ResolvedAsset {
            url: "//other.example/unsafe.js".into(),
            override_bytes: None,
        })
    });
    let blade = register_with(Environment::builder(MemoryLoader::new()), &options)
        .unwrap()
        .build();
    assert!(blade.render_str("@basecoatScripts", ValueMap::new()).is_err());
}

#[test]
fn publish_writes_skips_and_replaces_exact_files() {
    let temp = tempfile::tempdir().unwrap();
    let dest = temp.path().join("nested/assets");
    let first = assets::publish(&dest, false).unwrap();
    assert_eq!((first.written, first.skipped), (22, 0));
    for asset in assets::all() {
        assert_eq!(
            fs::read(dest.join(asset.path)).unwrap(),
            asset.bytes,
            "{}",
            asset.path
        );
    }

    let changed = dest.join(CSS);
    fs::write(&changed, b"local edit").unwrap();
    let skipped = assets::publish(&dest, false).unwrap();
    assert_eq!((skipped.written, skipped.skipped), (0, 22));
    assert_eq!(fs::read(&changed).unwrap(), b"local edit");
    let forced = assets::publish(&dest, true).unwrap();
    assert_eq!((forced.written, forced.skipped), (22, 0));
    assert_eq!(fs::read(changed).unwrap(), assets::get(CSS).unwrap().bytes);

    for bad_path in [Path::new(""), Path::new("invalid\0path"), &dest.join("../escape")] {
        assert!(matches!(
            assets::publish(bad_path, true),
            Err(oxblade_basecoat::Error::InvalidAssetDestination)
        ));
    }
    assert!(!dest.join("../escape").exists());
}

#[cfg(unix)]
#[test]
fn publishing_refuses_symlink_directories_and_files() {
    use std::os::unix::fs::symlink;

    let temp = tempfile::tempdir().unwrap();
    let dest = temp.path().join("assets");
    let other = temp.path().join("other");
    fs::create_dir(&other).unwrap();
    symlink(&other, &dest).unwrap();
    assert!(assets::publish(&dest, true).is_err());
    fs::remove_file(&dest).unwrap();
    fs::create_dir(&dest).unwrap();

    let css = dest.join("css");
    symlink(&other, &css).unwrap();
    assert!(assets::publish(&dest, true).is_err());
    fs::remove_file(&css).unwrap();
    fs::create_dir(&css).unwrap();

    let target = other.join("untouched");
    fs::write(&target, b"unchanged").unwrap();
    symlink(&target, dest.join(CSS)).unwrap();
    assert!(assets::publish(&dest, true).is_err());
    assert_eq!(fs::read(target).unwrap(), b"unchanged");
}

#[cfg(feature = "laravel")]
mod laravel_tests {
    use super::*;
    use laravel::{
        Application,
        testing::MakesHttpRequests,
        view::{use_csp_nonce, view},
    };
    use oxblade_basecoat::{BasecoatConfig, BasecoatServiceProvider};
    use oxblade_laravel::{BladeEngine, BladeServiceProvider};

    fn app(root: &Path, settings: Option<BasecoatConfig>) -> Application {
        let views = root.join("resources/views");
        fs::create_dir_all(&views).unwrap();
        fs::write(
            views.join("home.blade.html"),
            "@basecoatStyles<x-basecoat::scripts /><x-basecoat::theme-script nonce=\"explicit\" />",
        )
        .unwrap();

        Application::configure()
            .for_testing(root)
            .with_config(move |config, _| {
                if let Some(settings) = settings {
                    config.set(settings);
                }
            })
            .with_providers(|providers| {
                providers.add(BladeServiceProvider::new(|_| BladeEngine::new()));
                providers.add(BasecoatServiceProvider);
            })
            .create()
    }

    #[tokio::test]
    async fn laravel_serves_pinned_assets_and_hashes_local_overrides() {
        let temp = tempfile::tempdir().unwrap();
        let app = app(temp.path(), None);
        app.boot().await.unwrap();

        for path in [CSS, BUNDLE, COMPANION] {
            let response = app.get(format!("/vendor/basecoat/{path}")).await;
            response.assert_ok();
            assert_eq!(response.text().as_bytes(), assets::get(path).unwrap().bytes);
        }

        let render = async || {
            use_csp_nonce("from-laravel");
            view("home", ()).render().unwrap().into_string()
        };
        let page = app.scope(render).await;
        for path in [CSS, BUNDLE, COMPANION] {
            assert!(page.contains(&format!("/vendor/basecoat/{path}?id=")), "{page}");
            assert!(
                page.contains(&assets::sri_sha384(assets::get(path).unwrap().bytes)),
                "{page}"
            );
        }
        assert_eq!(page.matches("nonce=\"from-laravel\"").count(), 3);
        assert!(page.contains("<script nonce=\"explicit\">"));

        let override_path = temp.path().join("public/vendor/basecoat").join(CSS);
        fs::create_dir_all(override_path.parent().unwrap()).unwrap();
        let replaced = b"/* published style override */";
        fs::write(override_path, replaced).unwrap();
        let response = app.get(format!("/vendor/basecoat/{CSS}")).await;
        response.assert_ok();
        assert_eq!(response.text().as_bytes(), replaced);
        let page = app.scope(render).await;
        assert!(page.contains(&assets::sri_sha384(replaced)), "{page}");
        assert!(!page.contains(&assets::sri_sha384(assets::get(CSS).unwrap().bytes)));
    }

    #[tokio::test]
    async fn laravel_uses_explicit_config_defaults() {
        let temp = tempfile::tempdir().unwrap();
        let settings = BasecoatConfig::default()
            .asset_base_url("/static")
            .typeset(true)
            .integrity(false);
        let app = app(temp.path(), Some(settings));
        let page = app
            .scope(async || view("home", ()).render().unwrap().into_string())
            .await;
        for path in [CSS, TYPESET, BUNDLE, COMPANION] {
            assert!(page.contains(&format!("\"/static/{path}\"")), "{page}");
        }
        assert!(!page.contains("integrity="));
        assert!(!page.contains("nonce=\"\""));
    }
}
