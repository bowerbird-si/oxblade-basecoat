//! Exercise the Basecoat Data & Media markup through the public builder.

use oxblade::{
    engine::Environment,
    error::{ErrorKind, Result},
    loader::MemoryLoader,
    value::{Value, ValueMap},
};
use oxblade_basecoat::{icons, register};

fn blade() -> Result<Environment<MemoryLoader>> {
    Ok(register(Environment::builder(MemoryLoader::new()))?.build())
}

#[test]
fn table_composes_native_sections_and_passes_through_grid_slots() -> Result<()> {
    let html = blade()?.render_str(
        concat!(
            r#"<x-basecoat::table caption="Sales & returns" class="report" id="sales">"#,
            r#"<x-slot:toolbar><form>Filter</form></x-slot:toolbar>"#,
            r#"<x-slot:head><x-bc-table.row><x-bc-table.th>Item</x-bc-table.th></x-bc-table.row></x-slot:head>"#,
            r#"<x-bc-table.body><x-bc-table.row><x-bc-table.th scope="row">Books</x-bc-table.th><x-bc-table.td class="text-end">12</x-bc-table.td></x-bc-table.row></x-bc-table.body>"#,
            r#"<x-slot:foot><x-bc-table.row><x-bc-table.td colspan="2">Total</x-bc-table.td></x-bc-table.row></x-slot:foot>"#,
            r#"<x-slot:pagination><nav>Next page</nav></x-slot:pagination>"#,
            r#"</x-basecoat::table>"#,
            r#"<x-bc-table><x-bc-table.head class="muted" /><x-bc-table.body /><x-bc-table.foot /></x-bc-table>"#,
        ),
        Default::default(),
    )?;
    assert_eq!(
        html,
        concat!(
            r#"<form>Filter</form><div class="table-container"><table class="table report" id="sales"><caption>Sales &amp; returns</caption>"#,
            r#"<thead><tr><th scope="col">Item</th></tr></thead>"#,
            r#"<tbody><tr><th scope="row">Books</th><td class="text-end">12</td></tr></tbody>"#,
            r#"<tfoot><tr><td colspan="2">Total</td></tr></tfoot>"#,
            r#"</table></div><nav>Next page</nav>"#,
            r#"<div class="table-container"><table class="table"><thead class="muted"></thead><tbody></tbody><tfoot></tfoot></table></div>"#,
        ),
    );
    Ok(())
}

#[test]
fn avatars_and_key_labels_compose_with_slots() -> Result<()> {
    let html = blade()?.render_str(
        concat!(
            r#"<x-bc-avatar-group class="team">"#,
            r#"<x-bc-avatar size="lg" src=" /people/a.png?q=a&x=b " alt="A & B" fallback="AB">"#,
            r#"<x-slot:badge><svg></svg></x-slot:badge></x-bc-avatar>"#,
            r#"<x-bc-avatar size="sm"><span>CD</span><x-slot:badge></x-slot:badge></x-bc-avatar>"#,
            r#"<span data-count>+2</span></x-bc-avatar-group>"#,
            r#"<x-bc-kbd class="shortcut" aria-label="Control"><b>Ctrl</b></x-bc-kbd>"#,
        ),
        Default::default(),
    )?;
    assert_eq!(
        html,
        concat!(
            r#"<div class="avatar-group team">"#,
            r#"<span class="avatar" data-size="lg"><img src="/people/a.png?q=a&amp;x=b" alt="A &amp; B" /><span>AB</span><span class="avatar-badge"><svg></svg></span></span>"#,
            r#"<span class="avatar" data-size="sm"><span>CD</span><span class="avatar-badge"></span></span>"#,
            r#"<span data-count>+2</span></div>"#,
            r#"<kbd class="kbd shortcut" aria-label="Control"><b>Ctrl</b></kbd>"#,
        ),
    );
    Ok(())
}

#[test]
fn carousel_has_the_native_track_and_optional_direct_controls() -> Result<()> {
    let env = blade()?;
    let html = env.render_str(
        r#"<x-bc-carousel label="First & last" :controls="true"><li>One</li><li>Two</li></x-bc-carousel>"#,
        Default::default(),
    )?;
    assert!(html.starts_with(concat!(
        r#"<div class="carousel" role="region" aria-roledescription="carousel" aria-label="First &amp; last">"#,
        r#"<ul role="list" class="scrollbar" tabindex="0" aria-label="Slides"><li>One</li><li>Two</li></ul>"#,
        r#"<button type="button" class="btn absolute inset-y-0 -start-12 my-auto" data-variant="outline" data-size="icon-sm" aria-label="Previous slide" hidden><svg class="rtl:rotate-180""#
    )));
    assert!(html.contains(r#"</button><button type="button" class="btn absolute inset-y-0 -end-12 my-auto" data-variant="outline" data-size="icon-sm" aria-label="Next slide" hidden><svg class="rtl:rotate-180""#));
    assert!(html.ends_with("</svg></button></div>"));
    let html = env.render_str(
        r#"<x-bc-carousel :controls="false"><li>One</li></x-bc-carousel>"#,
        Default::default(),
    )?;
    assert_eq!(
        html,
        concat!(
            r#"<div class="carousel" role="region" aria-roledescription="carousel">"#,
            r#"<ul role="list" class="scrollbar" tabindex="0" aria-label="Slides"><li>One</li></ul></div>"#,
        )
    );
    Ok(())
}

#[test]
fn code_block_escapes_source_and_emits_the_basecoat_copy_hooks() -> Result<()> {
    let mut values = ValueMap::new();
    values.insert("source".into(), Value::string("  <p>Hi & bye</p>\n\n  second"));
    let env = blade()?;
    let html = env.render_str(
        r#"<x-bc-code-block filename="src/main.rs" title="CLI & output" language="rust" :code="source" />"#,
        values,
    )?;
    assert_eq!(
        html,
        format!(
            concat!(
                r#"<div class="code-block"><header><span>CLI &amp; output</span><div>"#,
                r#"<button type="button" class="btn" data-variant="ghost" data-size="icon-xs" data-copy aria-label="Copy code" title="Copy code">"#,
                "{}{}",
                r#"</button></div></header><pre class="scrollbar" tabindex="0" aria-label="CLI &amp; output"><code class="language-rust">"#,
                "  &lt;p&gt;Hi &amp; bye&lt;/p&gt;\n\n  second</code></pre></div>",
            ),
            icons::COPY,
            icons::CHECK,
        )
    );

    let html = env.render_str(
        r#"<x-bc-code-block filename="main.rs" :copy="false"><span>highlighted</span></x-bc-code-block><x-bc-code-block code="plain" />"#,
        Default::default(),
    )?;
    assert!(html.starts_with(concat!(
        r#"<div class="code-block"><header><span>main.rs</span></header>"#,
        r#"<pre class="scrollbar" tabindex="0" aria-label="main.rs"><code><span>highlighted</span></code></pre></div>"#,
        r#"<div class="code-block"><div><button"#,
    )));
    assert!(html.ends_with(r#"</button></div><pre class="scrollbar" tabindex="0" aria-label="Code"><code>plain</code></pre></div>"#));
    Ok(())
}

#[test]
fn chart_renders_only_the_canvas_for_basecoat_to_enhance() -> Result<()> {
    let html = blade()?.render_str(
        r#"<x-bc-chart id="visitors" label="Visits & signups" height="180" :width="320">Chart fallback</x-bc-chart><x-bc-chart />"#,
        Default::default(),
    )?;
    assert_eq!(
        html,
        r#"<canvas id="visitors" role="img" aria-label="Visits &amp; signups" height="180" width="320">Chart fallback</canvas><canvas role="img"></canvas>"#,
    );
    Ok(())
}

#[test]
fn attachment_keeps_the_card_link_and_action_buttons_independent() -> Result<()> {
    let html = blade()?.render_str(
        concat!(
            r#"<x-bc-attachment href=" /download?file=a&version=b " name="A & B.pdf" size="2 KB" data-state="ready">"#,
            r#"<x-slot:icon><svg></svg></x-slot:icon><small>PDF</small>"#,
            r#"<x-slot:actions><button type="button">Remove</button></x-slot:actions></x-bc-attachment>"#,
            r#"<x-bc-attachment meta="PDF · 4 KB" size="4 KB" />"#,
        ),
        Default::default(),
    )?;
    assert_eq!(
        html,
        concat!(
            r#"<div class="attachment" data-state="ready"><figure aria-hidden="true"><svg></svg></figure>"#,
            r#"<section><p dir="auto">A &amp; B.pdf</p><p>2 KB</p><small>PDF</small></section>"#,
            r#"<a href="/download?file=a&amp;version=b" aria-label="Open A &amp; B.pdf"></a>"#,
            r#"<div><button type="button">Remove</button></div></div>"#,
            r#"<div class="attachment"><section><p>PDF · 4 KB</p></section></div>"#,
        )
    );
    Ok(())
}

#[test]
fn chat_and_trace_preserve_the_basecoat_list_structure() -> Result<()> {
    let html = blade()?.render_str(
        concat!(
            r#"<ol class="message-group" role="list"><x-bc-message align="end">"#,
            r#"<x-slot:avatar><x-bc-avatar fallback="AB" aria-hidden="true" /></x-slot:avatar>"#,
            r#"<x-slot:header>Alex</x-slot:header>"#,
            r#"<x-bc-bubble align="end" variant="tinted"><p>Hello</p></x-bc-bubble>"#,
            r#"<x-slot:footer>Delivered</x-slot:footer></x-bc-message>"#,
            r#"<x-bc-message><x-bc-trace label="Build & deploy"><li><p class="trace-line"><span>Built</span></p></li></x-bc-trace></x-bc-message></ol>"#,
        ),
        Default::default(),
    )?;
    assert_eq!(
        html,
        concat!(
            r#"<ol class="message-group" role="list"><li class="message" data-align="end">"#,
            r#"<span class="avatar" aria-hidden="true"><span>AB</span></span>"#,
            r#"<div><header>Alex</header><div class="bubble" data-align="end" data-variant="tinted"><p>Hello</p></div><footer>Delivered</footer></div></li>"#,
            r#"<li class="message"><div><ol class="trace" role="list" aria-label="Build &amp; deploy"><li><p class="trace-line"><span>Built</span></p></li></ol></div></li></ol>"#,
        )
    );
    Ok(())
}

#[test]
fn rejects_invalid_ids_and_urls_before_emitting_html() -> Result<()> {
    let env = blade()?;
    let mut data = ValueMap::new();
    data.insert("url".into(), Value::string("javascript:alert(1)"));
    data.insert("id".into(), Value::string("with\tspace"));
    for template in [
        r#"<x-bc-avatar :src="url" />"#,
        r#"<x-bc-attachment :href="url" />"#,
        r#"<x-bc-table :action="url" />"#,
        r#"<x-bc-chart :id="id" />"#,
        r#"<x-bc-chart id="" />"#,
        r#"<x-bc-kbd :ID="id" />"#,
    ] {
        let rendered = env.render_str(template, data.clone());
        assert!(
            matches!(rendered, Err(error) if error.kind == ErrorKind::Render),
            "{template}"
        );
    }
    Ok(())
}

#[test]
fn props_and_plain_text_slots_are_escaped() -> Result<()> {
    let mut data = ValueMap::new();
    data.insert("payload".into(), Value::string(r#""><em>&quot;</em>"#));
    let env = register(Environment::builder(MemoryLoader::new()).plain_text(true))?.build();
    let html = env.render_str(
        concat!(
            r#"<x-bc-avatar :alt="payload" :fallback="payload" src="/me" />"#,
            r#"<x-bc-code-block :copy="false" :language="payload"><i>{{ payload }}</i></x-bc-code-block>"#,
        ),
        data,
    )?;
    let escaped = "&quot;&gt;&lt;em&gt;&amp;quot;&lt;/em&gt;";
    assert!(html.contains(&format!(r#"alt="{escaped}" /><span>{escaped}</span>"#)));
    assert!(html.contains(&format!(
        r#"<code class="language-{escaped}">&lt;i&gt;{escaped}&lt;/i&gt;</code>"#
    )));
    Ok(())
}
