//! Replay committed fuzz corpora against HTML-merging and component-rendering invariants in CI.

#[path = "../../../fuzz/src/attribute_merge.rs"]
mod attribute_merge;
#[path = "../../../fuzz/src/checks.rs"]
mod checks;
#[path = "../../../fuzz/src/component_render.rs"]
mod component_render;

use std::{
    fs, io,
    path::{Path, PathBuf},
};

use indexmap::IndexMap;
use oxblade::attributes::{AttributeBag, AttributeValue};
use oxblade_basecoat::html::{
    AttrDefault, merge_and_render_attributes, render_secondary_attrs, validate_id, validate_url,
};
use serde_json::Value;

fn corpus_files(target: &str) -> io::Result<Vec<PathBuf>> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../fuzz/corpus")
        .join(target);
    let mut files = Vec::new();
    for entry in fs::read_dir(&dir)? {
        let path = entry?.path();
        let hidden = path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.starts_with('.'));
        if !hidden && path.is_file() {
            files.push(path);
        }
    }
    files.sort();
    Ok(files)
}

#[test]
fn replay_attribute_merge_corpus() -> io::Result<()> {
    let files = corpus_files("fuzz_attribute_merge")?;
    assert!(
        files.len() >= 8,
        "expected at least 8 attribute-merge corpus seeds, found {}",
        files.len()
    );
    for path in files {
        let bytes = fs::read(&path)?;
        attribute_merge::run(&bytes);
    }
    Ok(())
}

#[test]
fn replay_component_render_corpus() -> io::Result<()> {
    let files = corpus_files("fuzz_component_render")?;
    assert!(
        files.len() >= 8,
        "expected at least 8 component-render corpus seeds, found {}",
        files.len()
    );
    for path in files {
        let bytes = fs::read(&path)?;
        component_render::run(&bytes);
    }
    Ok(())
}

#[test]
fn threat_model_core_invariants_hold() {
    for bad_url in [
        "javascript:alert(1)",
        "JaVaScRiPt:alert(1)",
        "\tjavascript:alert(1)",
        "java\0script:alert(1)",
        "java\nscript:alert(1)",
        "java\rscript:alert(1)",
        "vbscript:msgbox(1)",
        "data:text/html,<script>alert(1)</script>",
        "//evil.example/path",
        "/\\evil.example/path",
        "\\\\evil.example/path",
        "",
        "   ",
    ] {
        assert!(
            validate_url(bad_url).is_err(),
            "unsafe URL must be rejected: {bad_url:?}"
        );
    }

    for bad_id in ["", "has space", "has\ttab", "has\nnewline", "has\0nul"] {
        assert!(
            validate_id(bad_id).is_err(),
            "invalid ID must be rejected: {bad_id:?}"
        );
    }

    for blocked in [
        "onclick",
        "OnError",
        "ONFOCUS",
        "onpointerdown",
        "srcdoc",
        "SRCDOC",
        "formaction",
        "FormAction",
        "wire:click",
        "@click",
        "hx-get",
    ] {
        let mut map = IndexMap::new();
        map.insert(blocked.to_owned(), Value::String("x".to_owned()));
        assert!(
            render_secondary_attrs(&map, &[]).is_err(),
            "secondary attribute {blocked:?} must be rejected"
        );
    }

    let mut bag_entries = IndexMap::new();
    for (k, v) in [
        ("::class", "{'active': ok}"),
        ("@click.prevent", "save()"),
        ("v-model", "query"),
        ("x-on:click", "open = !open"),
        ("hx-get", "/items"),
        ("wire:click", "submit"),
        ("CLASS", "caller"),
    ] {
        bag_entries.insert(k.to_owned(), AttributeValue::Text(v.to_owned()));
    }
    let rendered = match merge_and_render_attributes(
        &AttributeBag::new(bag_entries),
        &[("class", AttrDefault::Text("btn"))],
    ) {
        Ok(rendered) => rendered,
        Err(err) => panic!("valid frontend bindings should render cleanly: {err}"),
    };
    checks::assert_safe_rendered_attrs(&rendered, false);
    assert!(rendered.contains("wire:click=\"submit\""));
    assert!(rendered.contains("hx-get=\"/items\""));
    assert!(rendered.contains("::class=\""));
}
