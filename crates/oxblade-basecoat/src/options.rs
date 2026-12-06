/// Component aliases and standalone asset URL settings.
///
/// ```
/// use oxblade_basecoat::Options;
/// let options = Options::new().namespace("ui").prefix(Some("kit")).tag_namespace(Some("ui"));
/// assert_eq!(options.namespace, "ui");
/// ```
#[derive(Clone, Debug)]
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
}

impl Default for Options {
    fn default() -> Self {
        Self {
            namespace: "basecoat".into(),
            prefix: Some("bc".into()),
            tag_namespace: None,
            asset_base_url: "/vendor/basecoat".into(),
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
}
