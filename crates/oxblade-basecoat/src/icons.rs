//! Original MIT-licensed geometric icons used by Basecoat components.
//!
//! ```
//! assert!(oxblade_basecoat::icons::CHECK.starts_with("<svg aria-hidden=\"true\""));
//! ```

macro_rules! icon {
    ($name:ident, $description:literal, $shape:expr) => {
        #[doc = $description]
        pub const $name: &str = concat!(
            r#"<svg aria-hidden="true" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">"#,
            $shape,
            "</svg>"
        );
    };
}

icon!(CHEVRON_DOWN, "A downward chevron.", r#"<path d="m6 9 6 6 6-6"/>"#);
icon!(
    CHEVRON_RIGHT,
    "A rightward chevron.",
    r#"<path d="m9 6 6 6-6 6"/>"#
);
icon!(
    CHEVRON_LEFT,
    "A leftward chevron.",
    r#"<path d="m15 6-6 6 6 6"/>"#
);
icon!(
    CHEVRONS_UP_DOWN,
    "A pair of opposing vertical chevrons.",
    r#"<path d="m8 9 4-4 4 4m-8 6 4 4 4-4"/>"#
);
icon!(CHECK, "A checkmark.", r#"<path d="m5 12 4 4 10-10"/>"#);
icon!(CLOSE, "A diagonal cross.", r#"<path d="m6 6 12 12M18 6 6 18"/>"#);
icon!(
    SEARCH,
    "A magnifying glass.",
    r#"<circle cx="10" cy="10" r="6"/><path d="m15 15 5 5"/>"#
);
icon!(
    INFO,
    "An information mark in a circle.",
    r#"<circle cx="12" cy="12" r="9"/><path d="M12 11v5m0-8h.01"/>"#
);
icon!(
    SUCCESS,
    "A checkmark in a circle.",
    r#"<circle cx="12" cy="12" r="9"/><path d="m8 12 3 3 5-6"/>"#
);
icon!(
    WARNING,
    "An exclamation mark in a warning triangle.",
    r#"<path d="M12 4 3 20h18L12 4Zm0 6v4m0 3h.01"/>"#
);
icon!(
    ERROR,
    "A diagonal cross in a circle.",
    r#"<circle cx="12" cy="12" r="9"/><path d="m9 9 6 6m0-6-6 6"/>"#
);
macro_rules! spinner_path {
    () => {
        r#"<path d="M12 4a8 8 0 1 1-8 8"/>"#
    };
}
icon!(SPINNER, "An open circular arc.", spinner_path!());
pub(crate) const SPINNER_PATH: &str = spinner_path!();
icon!(
    SUN,
    "A sun with eight rays.",
    r#"<circle cx="12" cy="12" r="4"/><path d="M12 2v2m0 16v2M2 12h2m16 0h2M5 5l1 1m12 12 1 1M5 19l1-1M18 6l1-1"/>"#
);
icon!(
    MOON,
    "A crescent moon.",
    r#"<path d="M18 16A8 8 0 0 1 8 6a8 8 0 1 0 10 10Z"/>"#
);
icon!(
    COPY,
    "Two overlapping sheets.",
    r#"<rect x="8" y="8" width="12" height="12" rx="2"/><path d="M16 8V6a2 2 0 0 0-2-2H6a2 2 0 0 0-2 2v8a2 2 0 0 0 2 2h2"/>"#
);
icon!(
    ELLIPSIS,
    "Three horizontal dots.",
    r#"<path d="M5 12h.01m7 0h.01m7 0h.01"/>"#
);
