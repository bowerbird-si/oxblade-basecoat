//! Pinned Basecoat UI files, publishing, and CSP-aware asset tags.

use std::{
    fs, io,
    io::Write as _,
    path::{Component, Path},
};

use base64::{Engine as _, engine::general_purpose::STANDARD};
use oxblade::{encode::e, error::Result};
use sha2::{Digest, Sha384};

use crate::{Error, Options, html::validate_url};

/// A file bundled with this release of Basecoat.
#[derive(Clone, Copy, Debug)]
pub struct AssetFile {
    /// Slash-separated path relative to the asset root.
    pub path: &'static str,
    /// MIME type without parameters.
    pub content_type: &'static str,
    /// Original pinned file contents.
    pub bytes: &'static [u8],
}

macro_rules! file {
    ($directory:literal, $name:literal, $mime:literal) => {
        AssetFile {
            path: concat!($directory, "/", $name),
            content_type: $mime,
            bytes: include_bytes!(concat!("../resources/assets/", $directory, "/", $name)),
        }
    };
}

const CSS: AssetFile = file!("css", "basecoat.cdn.min.css", "text/css");
const TYPESET: AssetFile = file!("css", "typeset.cdn.min.css", "text/css");

const ALL_JS: AssetFile = file!("js", "all.min.js", "text/javascript");
const CORE: AssetFile = file!("js", "basecoat.min.js", "text/javascript");
const COMPANION: AssetFile = file!("js", "oxblade-basecoat.min.js", "text/javascript");
const CHART: AssetFile = file!("js", "chart.min.js", "text/javascript");

macro_rules! pinned {
    ($($module:literal),+ $(,)?) => {
        const MODULES: &[(&str, AssetFile)] = &[
            $(($module, AssetFile {
                path: concat!("js/", $module, ".min.js"),
                content_type: "text/javascript",
                bytes: include_bytes!(concat!("../resources/assets/js/", $module, ".min.js")),
            }),)+
        ];
        static FILES: &[AssetFile] = &[
            CSS, TYPESET, file!("css", "basecoat.bundle.css", "text/css"),
            ALL_JS, CORE, COMPANION, file!("js", "oxblade-basecoat.js", "text/javascript"), CHART,
            $(AssetFile {
                path: concat!("js/", $module, ".min.js"),
                content_type: "text/javascript",
                bytes: include_bytes!(concat!("../resources/assets/js/", $module, ".min.js")),
            },)+
        ];
    };
}

pinned!(
    "accordion",
    "carousel",
    "code-block",
    "combobox",
    "command",
    "drawer",
    "dropdown-menu",
    "input-otp",
    "popover",
    "range",
    "select",
    "sidebar",
    "tabs",
    "toast",
);

/// List the bundled Basecoat v1.3.0 and companion files.
///
/// ```
/// assert_eq!(oxblade_basecoat::assets::all().len(), 22);
/// ```
pub fn all() -> &'static [AssetFile] {
    FILES
}

/// Look up a bundled file by its exact relative path.
///
/// ```
/// assert!(oxblade_basecoat::assets::get("js/all.min.js").is_some());
/// ```
pub fn get(path: &str) -> Option<&'static AssetFile> {
    all().iter().find(|file| file.path == path)
}

/// Calculate an SRI digest of the bytes that will be served.
///
/// ```
/// assert!(oxblade_basecoat::assets::sri_sha384(b"example").starts_with("sha384-"));
/// ```
pub fn sri_sha384(bytes: &[u8]) -> String {
    format!("sha384-{}", STANDARD.encode(Sha384::digest(bytes)))
}

/// Counts from a successful asset publication.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PublishReport {
    /// Number of assets created or replaced.
    pub written: usize,
    /// Number of pre-existing assets left untouched.
    pub skipped: usize,
}

/// Copy all pinned assets into a directory, optionally replacing existing regular files.
///
/// The destination and its ancestors must not be symlinks. Use a directory whose
/// entries cannot be concurrently renamed by untrusted users. Each file is
/// written atomically, but publication of the whole set is not transactional.
///
/// ```
/// let dir = tempfile::tempdir()?;
/// let report = oxblade_basecoat::assets::publish(dir.path(), false)?;
/// assert_eq!(report.written, 22);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn publish(destination: &Path, force: bool) -> std::result::Result<PublishReport, Error> {
    if destination.as_os_str().is_empty()
        || destination.as_os_str().as_encoded_bytes().contains(&0)
        || destination.components().any(|part| part == Component::ParentDir)
    {
        return Err(Error::InvalidAssetDestination);
    }

    let mut directory = if destination.is_absolute() {
        Default::default()
    } else {
        std::env::current_dir()?
    };
    for part in destination.components() {
        directory.push(part.as_os_str());
        // Prefixes and roots are not creatable directory entries.
        if matches!(part, Component::Normal(_)) {
            ensure_directory(&directory)?;
        }
    }
    for subdirectory in ["css", "js"] {
        ensure_directory(&directory.join(subdirectory))?;
    }

    let mut report = PublishReport::default();
    for asset in all() {
        let path = directory.join(asset.path);
        match fs::symlink_metadata(&path) {
            Ok(metadata) if !metadata.is_file() => return Err(Error::InvalidAssetDestination),
            Ok(_) if !force => {
                report.skipped += 1;
                continue;
            }
            Ok(_) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error.into()),
        }
        let parent = path.parent().ok_or(Error::InvalidAssetDestination)?;
        let mut builder = tempfile::Builder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            builder.permissions(fs::Permissions::from_mode(0o666));
        }
        let mut file = builder.tempfile_in(parent)?;
        file.write_all(asset.bytes)?;
        let result = if force {
            file.persist(&path)
        } else {
            file.persist_noclobber(&path)
        };
        match result {
            Ok(_) => report.written += 1,
            Err(error) if !force && error.error.kind() == io::ErrorKind::AlreadyExists => {
                report.skipped += 1;
            }
            Err(error) => return Err(error.error.into()),
        }
    }
    Ok(report)
}

fn ensure_directory(path: &Path) -> std::result::Result<(), Error> {
    match fs::create_dir(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
            if fs::symlink_metadata(path)?.is_dir() {
                Ok(())
            } else {
                Err(Error::InvalidAssetDestination)
            }
        }
        Err(error) => Err(error.into()),
    }
}

/// A runtime URL and optional replacement for the pinned file's bytes.
#[derive(Debug)]
pub struct ResolvedAsset {
    /// URL to emit in the asset tag.
    pub url: String,
    /// Bytes served in place of the pinned file, used when calculating SRI.
    pub override_bytes: Option<Vec<u8>>,
}

/// Resolves a file at render time. Receives the asset, its default URL, and
/// whether SRI is needed. Use the default URL unchanged to keep the configured prefix.
pub type AssetResolver = dyn Fn(&AssetFile, String, bool) -> Result<ResolvedAsset> + Send + Sync;

/// Render stylesheet tags for Basecoat and optionally its typeset stylesheet.
///
/// ```
/// use oxblade_basecoat::assets::styles_html;
/// let html = styles_html("/static", true, true, None, None)?;
/// assert!(html.contains("/static/css/typeset.cdn.min.css"));
/// # Ok::<(), oxblade::error::Error>(())
/// ```
pub fn styles_html(
    base_url: &str,
    typeset: bool,
    integrity: bool,
    nonce: Option<&str>,
    resolver: Option<&AssetResolver>,
) -> Result<String> {
    let base_url = validate_base_url(base_url)?;
    let mut html = asset_tag(&CSS, base_url, integrity, nonce, resolver)?;
    if typeset {
        html.push_str(&asset_tag(&TYPESET, base_url, integrity, nonce, resolver)?);
    }
    Ok(html)
}

/// Render the full bundle or a selection of named modules, plus the companion script.
/// Enable `chart` to append Basecoat's Chart.js adapter (Chart.js itself is not bundled).
///
/// ```
/// use oxblade_basecoat::assets::scripts_html;
/// let html = scripts_html("/static", None, false, true, None, None)?;
/// assert!(html.contains("/static/js/all.min.js"));
/// # Ok::<(), oxblade::error::Error>(())
/// ```
pub fn scripts_html(
    base_url: &str,
    modules: Option<&[String]>,
    mut chart: bool,
    integrity: bool,
    nonce: Option<&str>,
    resolver: Option<&AssetResolver>,
) -> Result<String> {
    let base_url = validate_base_url(base_url)?;
    let mut files = Vec::new();
    if let Some(modules) = modules {
        if modules.len() > crate::html::MAX_ITEMS {
            return Err(Error::LimitExceeded("too many Basecoat script modules").into());
        }
        files.push(&CORE);
        for module in modules {
            if module == "chart" {
                chart = true;
                continue;
            }
            let (_, asset) = MODULES
                .iter()
                .find(|(name, _)| name == module)
                .ok_or_else(|| Error::UnknownAssetModule(module.clone()))?;
            if !files.iter().any(|file| file.path == asset.path) {
                files.push(asset);
            }
        }
    } else {
        files.push(&ALL_JS);
    }
    files.push(&COMPANION);
    if chart {
        files.push(&CHART);
    }
    let mut html = String::new();
    for asset in files {
        html.push_str(&asset_tag(asset, base_url, integrity, nonce, resolver)?);
    }
    Ok(html)
}

/// Render the opt-in head script that applies Basecoat's saved theme before first paint.
///
/// ```
/// assert!(oxblade_basecoat::assets::theme_script_html(Some("example")).contains("themeMode"));
/// ```
pub fn theme_script_html(nonce: Option<&str>) -> String {
    let nonce = nonce_attribute(nonce);
    format!(
        "<script{nonce}>(()=>{{try{{const m=localStorage.getItem('themeMode');if(m?m==='dark':matchMedia('(prefers-color-scheme:dark)').matches)document.documentElement.classList.add('dark');else document.documentElement.classList.remove('dark')}}catch(_){{}}}})();</script>"
    )
}

fn validate_base_url(base_url: &str) -> Result<&str> {
    let base_url = validate_url(base_url)?;
    if base_url.contains(['?', '#']) {
        return Err(Error::UnsafeUrl.into());
    }
    Ok(base_url.trim_end_matches('/'))
}

fn asset_tag(
    asset: &AssetFile,
    base_url: &str,
    integrity: bool,
    nonce: Option<&str>,
    resolver: Option<&AssetResolver>,
) -> Result<String> {
    let url = format!("{base_url}/{}", asset.path);
    let resolved = match resolver {
        Some(resolve) => resolve(asset, url, integrity)?,
        None => ResolvedAsset {
            url,
            override_bytes: None,
        },
    };
    let url = e(validate_url(&resolved.url)?);
    let integrity = if integrity {
        let hash = sri_sha384(resolved.override_bytes.as_deref().unwrap_or(asset.bytes));
        format!(" integrity=\"{hash}\" crossorigin=\"anonymous\"")
    } else {
        String::new()
    };
    let nonce = nonce_attribute(nonce);
    if asset.content_type == "text/css" {
        Ok(format!(
            "<link rel=\"stylesheet\" href=\"{url}\"{integrity}{nonce}>"
        ))
    } else {
        Ok(format!(
            "<script src=\"{url}\" defer data-navigate-once{integrity}{nonce}></script>"
        ))
    }
}

fn nonce_attribute(nonce: Option<&str>) -> String {
    nonce.map_or_else(String::new, |nonce| format!(" nonce=\"{}\"", e(nonce)))
}

pub(crate) struct AssetRuntime(pub(crate) Options);

impl AssetRuntime {
    fn nonce(&self, explicit: Option<&str>) -> Option<String> {
        explicit
            .map(str::to_owned)
            .or_else(|| self.0.nonce.as_ref().and_then(|resolve| resolve()))
    }

    pub(crate) fn styles(
        &self,
        typeset: Option<bool>,
        integrity: Option<bool>,
        nonce: Option<&str>,
    ) -> Result<String> {
        styles_html(
            &self.0.asset_base_url,
            typeset.unwrap_or(self.0.typeset),
            integrity.unwrap_or(self.0.integrity),
            self.nonce(nonce).as_deref(),
            self.0.resolver.as_deref(),
        )
    }

    pub(crate) fn scripts(
        &self,
        modules: Option<&[String]>,
        chart: bool,
        integrity: Option<bool>,
        nonce: Option<&str>,
    ) -> Result<String> {
        scripts_html(
            &self.0.asset_base_url,
            modules,
            chart,
            integrity.unwrap_or(self.0.integrity),
            self.nonce(nonce).as_deref(),
            self.0.resolver.as_deref(),
        )
    }

    pub(crate) fn theme_script(&self, nonce: Option<&str>) -> String {
        theme_script_html(self.nonce(nonce).as_deref())
    }
}
