use std::sync::Arc;

use oxblade::{
    engine::EnvironmentBuilder,
    error::Result,
    extend::{ComponentContext, DirectiveArgs, Output},
    loader::Loader,
    render::components::ComponentRegistration,
    value::Value,
};

use crate::{Error, assets::AssetRuntime, html::MAX_ITEMS};

pub(super) const REGISTRATIONS: &[ComponentRegistration] = &[
    Styles::OXBLADE_COMPONENT,
    Scripts::OXBLADE_COMPONENT,
    ThemeScript::OXBLADE_COMPONENT,
];

#[derive(serde::Deserialize, oxblade::Shape)]
struct Styles {
    typeset: Option<bool>,
    integrity: Option<bool>,
    nonce: Option<String>,
}

#[oxblade::component("basecoat::styles")]
impl Styles {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        let runtime = cx.service::<Arc<AssetRuntime>>()?;
        out.raw(&runtime.styles(self.typeset, self.integrity, self.nonce.as_deref())?)
    }
}

#[derive(serde::Deserialize, oxblade::Shape)]
struct Scripts {
    modules: Option<Vec<String>>,
    #[serde(default)]
    chart: bool,
    integrity: Option<bool>,
    nonce: Option<String>,
}

#[oxblade::component("basecoat::scripts")]
impl Scripts {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        let runtime = cx.service::<Arc<AssetRuntime>>()?;
        out.raw(&runtime.scripts(
            self.modules.as_deref(),
            self.chart,
            self.integrity,
            self.nonce.as_deref(),
        )?)
    }
}

#[derive(serde::Deserialize, oxblade::Shape)]
struct ThemeScript {
    nonce: Option<String>,
}

#[oxblade::component("basecoat::theme-script")]
impl ThemeScript {
    fn render(&self, cx: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        let runtime = cx.service::<Arc<AssetRuntime>>()?;
        out.raw(&runtime.theme_script(self.nonce.as_deref()))
    }
}

pub(crate) fn directives<L: Loader>(
    builder: EnvironmentBuilder<L>,
    runtime: Arc<AssetRuntime>,
) -> Result<EnvironmentBuilder<L>> {
    let styles = runtime.clone();
    let scripts = runtime.clone();
    builder
        .directive_fn("basecoatStyles", move |args, out, _| {
            let [typeset, integrity, nonce] = arguments(args, ["typeset", "integrity", "nonce"])?;
            out.raw(&styles.styles(boolean(typeset)?, boolean(integrity)?, string(nonce)?)?)
        })?
        .directive_fn("basecoatScripts", move |args, out, _| {
            let [modules, chart, integrity, nonce] =
                arguments(args, ["modules", "chart", "integrity", "nonce"])?;
            out.raw(&scripts.scripts(
                module_list(modules)?.as_deref(),
                boolean(chart)?.unwrap_or(false),
                boolean(integrity)?,
                string(nonce)?,
            )?)
        })?
        .directive_fn("basecoatThemeScript", move |args, out, _| {
            let [nonce] = arguments(args, ["nonce"])?;
            out.raw(&runtime.theme_script(string(nonce)?))
        })
}

fn arguments<'r, 'a, const N: usize>(
    args: DirectiveArgs<'r, 'a>,
    names: [&str; N],
) -> Result<[Option<&'r Value<'a>>; N]> {
    let mut values = [None; N];
    let mut next = 0;
    for (label, value) in args.iter_labeled() {
        let index = if let Some(label) = label {
            names
                .iter()
                .position(|name| *name == label)
                .ok_or(Error::InvalidConfig("unknown Basecoat directive argument"))?
        } else {
            let index = next;
            next += 1;
            index
        };
        let slot = values
            .get_mut(index)
            .ok_or(Error::InvalidConfig("too many Basecoat directive arguments"))?;
        if slot.replace(value).is_some() {
            return Err(Error::InvalidConfig("duplicate Basecoat directive argument").into());
        }
    }
    Ok(values.map(|value| value.filter(|value| !value.is_null())))
}

fn boolean(value: Option<&Value<'_>>) -> Result<Option<bool>> {
    match value {
        None => Ok(None),
        Some(Value::Bool(value) | Value::Json(serde_json::Value::Bool(value))) => Ok(Some(*value)),
        Some(_) => Err(Error::InvalidConfig("expected a Boolean Basecoat directive argument").into()),
    }
}

fn string<'r>(value: Option<&'r Value<'_>>) -> Result<Option<&'r str>> {
    value
        .map(|value| {
            value
                .as_str()
                .ok_or_else(|| Error::InvalidConfig("expected a string Basecoat directive argument").into())
        })
        .transpose()
}

fn module_list(value: Option<&Value<'_>>) -> Result<Option<Vec<String>>> {
    let invalid = || Error::InvalidConfig("expected a list of Basecoat script module names");
    let Some(value) = value else { return Ok(None) };
    let modules: std::result::Result<Vec<_>, _> = match value {
        Value::List(items) => {
            check_module_count(items.len())?;
            items
                .iter()
                .map(|item| item.as_str().map(str::to_owned).ok_or_else(invalid))
                .collect()
        }
        Value::Json(serde_json::Value::Array(items)) => {
            check_module_count(items.len())?;
            items
                .iter()
                .map(|item| item.as_str().map(str::to_owned).ok_or_else(invalid))
                .collect()
        }
        _ => return Err(invalid().into()),
    };
    Ok(Some(modules?))
}

fn check_module_count(len: usize) -> Result<()> {
    if len > MAX_ITEMS {
        return Err(Error::LimitExceeded("too many Basecoat script modules").into());
    }
    Ok(())
}
