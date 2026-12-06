//! Exercise Basecoat layout, breadcrumb, pagination, and tooltip rendering through Blade.

use oxblade::{
    engine::Environment,
    error::{ErrorKind, Result},
    loader::MemoryLoader,
    value::{Value, ValueMap},
};
use oxblade_basecoat::{html::MAX_ITEMS, register};

fn blade() -> Result<Environment<MemoryLoader>> {
    Ok(register(Environment::builder(MemoryLoader::new()))?.build())
}

#[test]
fn cards_support_structured_and_composed_markup() -> Result<()> {
    let html = blade()?.render_str(
        concat!(
            r#"<x-basecoat::card title="Fallback" description="Description" class="extra"><x-slot:title><em>Title</em></x-slot:title><x-slot:action><button>Act</button></x-slot:action>Body<x-slot:footer>Footer</x-slot:footer></x-basecoat::card>"#,
            r#"<x-basecoat::card title="Ignored"><x-slot:header><h3>Custom header</h3></x-slot:header>Body</x-basecoat::card>"#,
            r#"<x-basecoat::card><x-basecoat::card.header title="Composed" /><x-basecoat::card.content class="extra">Content</x-basecoat::card.content><x-basecoat::card.footer>End</x-basecoat::card.footer></x-basecoat::card>"#,
            r#"<x-basecoat::card :raw="true" title="Raw"><section>Ready</section></x-basecoat::card>"#,
            r#"<x-basecoat::card>Body<x-slot:footer>End</x-slot:footer></x-basecoat::card>"#,
        ),
        Default::default(),
    )?;
    assert_eq!(
        html,
        concat!(
            r#"<div class="card extra"><header><h2><em>Title</em></h2><p>Description</p><div class="card-action"><button>Act</button></div></header><section>Body</section><footer>Footer</footer></div>"#,
            r#"<div class="card"><header><h3>Custom header</h3></header><section>Body</section></div>"#,
            r#"<div class="card"><header><h2>Composed</h2></header><section class="extra">Content</section><footer>End</footer></div>"#,
            r#"<div class="card"><header><h2>Raw</h2></header><section>Ready</section></div>"#,
            r#"<div class="card"><section>Body</section><footer>End</footer></div>"#,
        )
    );
    Ok(())
}

#[test]
fn layouts_render_native_disclosures_and_basecoat_attributes() -> Result<()> {
    let html = blade()?.render_str(
        concat!(
            r#"<x-basecoat::accordion :multiple="true"><x-basecoat::accordion.item :open="true" title="Fallback"><x-slot:title><em>Open</em></x-slot:title>Answer</x-basecoat::accordion.item><x-basecoat::accordion.item :disabled="true" title="Closed">Closed body</x-basecoat::accordion.item></x-basecoat::accordion>"#,
            r#"<x-basecoat::collapsible :open="true" title="Fallback"><x-slot:trigger><b>Trigger</b></x-slot:trigger><p>Body</p></x-basecoat::collapsible>"#,
            r#"<x-basecoat::collapsible title="More">Body</x-basecoat::collapsible>"#,
            r#"<x-basecoat::separator /><x-basecoat::separator orientation="vertical" /><x-basecoat::separator :decorative="true" />"#,
            r#"<x-basecoat::scroll-area label="Recent items" class="overflow-auto">Items</x-basecoat::scroll-area>"#,
            r#"<x-basecoat::aspect-ratio ratio="video" class="custom" /><x-basecoat::aspect-ratio ratio="square" /><x-basecoat::aspect-ratio ratio="9/16" /><x-basecoat::aspect-ratio :ratio="1.5" />"#,
            r#"<x-basecoat::direction>Text</x-basecoat::direction><x-basecoat::direction dir="ltr" lang="en" /><x-basecoat::direction dir="auto" />"#,
            r#"<x-basecoat::item variant="outline" size="sm" title="Title" description="Details"><x-slot:media><svg></svg></x-slot:media><b>More</b><x-slot:actions><a href="/more">Go</a></x-slot:actions></x-basecoat::item>"#,
        ),
        Default::default(),
    )?;
    for expected in [
        r#"<section class="accordion" data-multiple="data-multiple"><details class="group border-b last:border-b-0" open="open"><summary><h2><em>Open</em></h2><svg aria-hidden="true""#,
        r#"</svg></summary><section>Answer</section></details><details class="group border-b last:border-b-0" aria-disabled="true"><summary><h2>Closed</h2>"#,
        r#"<details open="open"><summary><b>Trigger</b></summary><p>Body</p></details><details><summary>More</summary>Body</details>"#,
        r#"<hr role="separator"><hr role="separator" aria-orientation="vertical"><hr role="none">"#,
        r#"<div class="scrollbar overflow-auto" role="region" tabindex="0" aria-label="Recent items">Items</div>"#,
        r#"<div class="aspect-video custom"></div><div class="aspect-square"></div>"#,
        r#"style="aspect-ratio: 9 / 16""#,
        r#"style="aspect-ratio: 1.5""#,
        r#"<div dir="rtl">Text</div><div dir="ltr" lang="en"></div><div dir="auto"></div>"#,
        r#"<article class="item" data-variant="outline" data-size="sm"><figure><svg></svg></figure><section><h3>Title</h3><p>Details</p><b>More</b></section><aside><a href="/more">Go</a></aside></article>"#,
    ] {
        assert!(html.contains(expected), "missing {expected} in {html}");
    }
    Ok(())
}

#[test]
fn breadcrumbs_render_escaped_structured_data_and_custom_ordered_lists() -> Result<()> {
    let env = blade()?;
    let html = env.render_str(
        r#"<x-bc-breadcrumb :items="crumbs" /><x-bc-breadcrumb aria-label="Site"><ol class="custom"><li>Custom</li></ol></x-bc-breadcrumb>"#,
        crumbs(&serde_json::json!([
            {"label": r#"<Home & "away">"#, "href": " /home?x=1&y=2 "},
            {"label": "Current", "href": "/current"},
        ])),
    )?;
    assert!(html.starts_with(r#"<nav class="breadcrumb" aria-label="Breadcrumb"><ol><li><a href="/home?x=1&amp;y=2">&lt;Home &amp; &quot;away&quot;&gt;</a></li><li aria-hidden="true"><svg data-rtl-flip"#));
    assert!(html.ends_with(concat!(
        r#"</svg></li><li><span aria-current="page">Current</span></li></ol></nav>"#,
        r#"<nav class="breadcrumb" aria-label="Site"><ol class="custom"><li>Custom</li></ol></nav>"#,
    )));
    let html = env.render_str(
        r#"<x-bc-breadcrumb :items="crumbs" separator="slash" />"#,
        crumbs(&serde_json::json!([
            {"label": "Here", "current": true},
            {"label": "Next", "href": "/next"},
        ])),
    )?;
    assert!(html.contains(r#"<li><span aria-current="page">Here</span></li><li aria-hidden="true">/</li><li><a href="/next">Next</a></li>"#));
    Ok(())
}

fn crumbs(data: &serde_json::Value) -> ValueMap<'_> {
    ValueMap::from_iter([("crumbs".into(), Value::Json(data))])
}

#[test]
fn pagination_preserves_query_and_fragment_and_renders_a_page_window() -> Result<()> {
    let env = blade()?;
    let data = ValueMap::from_iter([
        ("base".into(), Value::string("/posts?sort=new&page=9#results")),
        ("label".into(), Value::string("<Back & previous>")),
    ]);
    let html = env.render_str(
        r#"<x-bc-pagination :current="5" :total="20" :base-url="base" previous-url="/back" :previous-label="label" />"#,
        data,
    )?;
    for expected in [
        r#"<nav role="navigation" aria-label="pagination" class="mx-auto flex w-full justify-center"><ul class="flex flex-row items-center gap-1">"#,
        r#"<a href="/back" class="btn" data-variant="ghost"><svg class="rtl:rotate-180""#,
        r#"<span>&lt;Back &amp; previous&gt;</span>"#,
        r#"<a href="/posts?sort=new&amp;page=5#results" class="btn" data-variant="outline" data-size="icon" aria-current="page">5</a>"#,
        r#"<a href="/posts?sort=new&amp;page=6#results" class="btn" data-variant="ghost"><span>Next</span>"#,
        r#"<a href="/posts?sort=new&amp;page=20#results""#,
        oxblade_basecoat::icons::ELLIPSIS,
    ] {
        assert!(html.contains(expected), "missing {expected} in {html}");
    }
    assert_eq!(html.matches(r#"aria-current="page""#).count(), 1);
    assert!(!html.contains("page=9"));
    let html = env.render_str(
        r#"<x-bc-pagination :total="1" /><x-bc-pagination next-url="/older" next-label="Older" /><x-bc-pagination><ul><li>Custom</li></ul></x-bc-pagination>"#,
        Default::default(),
    )?;
    assert!(html.contains(
        r#"href="?page=1" class="btn" data-variant="outline" data-size="icon" aria-current="page">1"#
    ));
    assert!(html.contains(r#"href="/older" class="btn" data-variant="ghost"><span>Older</span>"#));
    assert!(!html.contains("Previous"));
    assert!(html.ends_with("<ul><li>Custom</li></ul></nav>"));
    Ok(())
}

#[test]
fn tooltip_keeps_only_trusted_slot_markup() -> Result<()> {
    let data = ValueMap::from_iter([("payload".into(), Value::string(r#""><img src=x>"#))]);
    let template = concat!(
        r#"<x-basecoat::tooltip :text="payload"><i>Target</i></x-basecoat::tooltip>"#,
        r#"<x-basecoat::tooltip tag="button" text="Tip" side="inline-start" align="end" class="btn">Button</x-basecoat::tooltip>"#,
        r#"<x-basecoat::card :title="payload"><b>Body</b></x-basecoat::card>"#,
    );
    let html = blade()?.render_str(template, data.clone())?;
    assert!(html.contains(r#"<span data-tooltip="&quot;&gt;&lt;img src=x&gt;"><i>Target</i></span>"#));
    assert!(html.contains(r#"<button type="button" data-tooltip="Tip" data-side="inline-start" data-align="end" class="btn">Button</button>"#));
    assert!(html.contains("<h2>&quot;&gt;&lt;img src=x&gt;</h2>"));
    assert!(!html.contains("<img"));

    let env = register(Environment::builder(MemoryLoader::new()).plain_text(true))?.build();
    let html = env.render_str(template, data)?;
    assert!(html.contains("&lt;i&gt;Target&lt;/i&gt;"));
    assert!(html.contains("&lt;b&gt;Body&lt;/b&gt;"));
    Ok(())
}

#[test]
fn invalid_options_and_urls_are_rejected_and_structured_lists_are_bounded() -> Result<()> {
    let env = blade()?;
    for template in [
        r#"<x-bc-separator orientation="diagonal" />"#,
        r#"<x-bc-aspect-ratio ratio="16/0" />"#,
        r#"<x-bc-aspect-ratio ratio="1; color: red" />"#,
        r#"<x-bc-aspect-ratio ratio="1 / 2 / 3" />"#,
        r#"<x-bc-direction dir="sideways" />"#,
        r#"<x-bc-item variant="invalid" />"#,
        r#"<x-bc-item size="invalid" />"#,
        r#"<x-bc-tooltip />"#,
        r#"<x-bc-tooltip text=" " />"#,
        r#"<x-bc-tooltip text="Tip" side="invalid" />"#,
        r#"<x-bc-tooltip text="Tip" align="invalid" />"#,
        r#"<x-bc-tooltip text="Tip" tag="script" />"#,
        r#"<x-bc-tooltip text="Tip" tag="a" href="javascript:run" />"#,
        r#"<x-bc-pagination :current="3" :total="2" />"#,
        r#"<x-bc-pagination :total="0" />"#,
        r#"<x-bc-pagination :total="3" base-url="javascript:run" />"#,
        r#"<x-bc-pagination previous-url="//evil.example" />"#,
        r#"<x-bc-pagination next-url="data:text/html,test" />"#,
    ] {
        let error = env.render_str(template, Default::default());
        assert!(
            matches!(error, Err(error) if error.kind == ErrorKind::Render),
            "{template}"
        );
    }

    let breadcrumb = r#"<x-bc-breadcrumb :items="crumbs" />"#;
    let unsafe_crumb = serde_json::json!([{"label": "Current", "href": "javascript:run"}]);
    assert!(
        matches!(env.render_str(breadcrumb, crumbs(&unsafe_crumb)), Err(error) if error.kind == ErrorKind::Render)
    );
    let multiple_current = serde_json::json!([
        {"label": "First", "current": true}, {"label": "Second", "current": true}
    ]);
    assert!(
        matches!(env.render_str(breadcrumb, crumbs(&multiple_current)), Err(error) if error.kind == ErrorKind::Render)
    );

    let oversized = serde_json::Value::Array(vec![serde_json::json!({"label": "Page"}); MAX_ITEMS + 1]);
    assert!(
        matches!(env.render_str(breadcrumb, crumbs(&oversized)), Err(error) if error.kind == ErrorKind::Limit)
    );
    let pagination = format!(r#"<x-bc-pagination :total="{}" />"#, MAX_ITEMS + 1);
    assert!(
        matches!(env.render_str(&pagination, Default::default()), Err(error) if error.kind == ErrorKind::Limit)
    );
    Ok(())
}
