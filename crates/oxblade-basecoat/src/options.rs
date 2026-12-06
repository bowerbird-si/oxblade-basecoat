use std::{fmt, sync::Arc};

use crate::assets::{AssetFile, AssetResolver, ResolvedAsset};

/// Component aliases and standalone asset URL settings.
///
/// ```
/// use oxblade_basecoat::Options;
/// let options = Options::new().namespace("ui").prefix(Some("kit")).tag_namespace(Some("ui"));
/// assert_eq!(options.namespace, "ui");
/// ```
#[derive(Clone)]
#[non_exhaustive]
pub struct Options {
    /// Additional qualified alias namespace, if different from `basecoat`.
    pub namespace: String,
    /// Optional short alias prefix, as in `<x-bc-button>`.
    pub prefix: Option<String>,
    /// Optional opt-in namespace for bare tags, as in `<bc:button>`.
    pub tag_namespace: Option<String>,
    /// Base URL for standalone asset tags.
    pub asset_base_url: String,
    /// Whether styles include the typeset stylesheet by default.
    pub typeset: bool,
    /// Whether external asset tags include SRI by default.
    pub integrity: bool,
    pub(crate) resolver: Option<Arc<AssetResolver>>,
    pub(crate) nonce: Option<Arc<dyn Fn() -> Option<String> + Send + Sync>>,
}

impl fmt::Debug for Options {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Options")
            .field("namespace", &self.namespace)
            .field("prefix", &self.prefix)
            .field("tag_namespace", &self.tag_namespace)
            .field("asset_base_url", &self.asset_base_url)
            .field("typeset", &self.typeset)
            .field("integrity", &self.integrity)
            .finish_non_exhaustive()
    }
}

impl Default for Options {
    fn default() -> Self {
        Self {
            namespace: "basecoat".into(),
            prefix: Some("bc".into()),
            tag_namespace: None,
            asset_base_url: "/vendor/basecoat".into(),
            typeset: false,
            integrity: true,
            resolver: None,
            nonce: None,
        }
    }
}

impl Options {
    /// Start with the canonical names and the short `bc` aliases.
    pub fn new() -> Self {
        Self::default()
    }

    /// Add exact qualified aliases under this namespace, such as `<x-ui::button>`.
    pub fn namespace(mut self, namespace: impl Into<String>) -> Self {
        self.namespace = namespace.into();
        self
    }

    /// Configure short aliases. Pass `None` to disable them.
    pub fn prefix(mut self, prefix: Option<&str>) -> Self {
        self.prefix = prefix.map(str::to_owned);
        self
    }

    /// Enable bare namespaced tags. This requires a short alias prefix.
    pub fn tag_namespace(mut self, namespace: Option<&str>) -> Self {
        self.tag_namespace = namespace.map(str::to_owned);
        self
    }

    /// Configure the base URL for standalone asset tags, such as `/static/basecoat`.
    pub fn asset_base_url(mut self, url: impl Into<String>) -> Self {
        self.asset_base_url = url.into();
        self
    }

    /// Include the typeset stylesheet by default. A render can override this.
    pub fn typeset(mut self, enabled: bool) -> Self {
        self.typeset = enabled;
        self
    }

    /// Include SRI on external assets by default. A render can override this.
    pub fn integrity(mut self, enabled: bool) -> Self {
        self.integrity = enabled;
        self
    }

    /// Set a render-time hook for asset URLs and optional override bytes.
    ///
    /// The hook receives the pinned asset, the default URL, and whether SRI is needed.
    pub fn asset_resolver(
        mut self,
        resolver: impl Fn(&AssetFile, String, bool) -> oxblade::error::Result<ResolvedAsset>
        + Send
        + Sync
        + 'static,
    ) -> Self {
        self.resolver = Some(Arc::new(resolver));
        self
    }

    /// Read a runtime CSP nonce when the template does not supply one explicitly.
    pub fn nonce_resolver(mut self, nonce: impl Fn() -> Option<String> + Send + Sync + 'static) -> Self {
        self.nonce = Some(Arc::new(nonce));
        self
    }
}
