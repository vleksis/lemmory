use minijinja::Environment;
use minijinja::value::Serde;
use serde::Serialize;

macro_rules! template {
    ($path:literal) => {
        include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/templates/", $path))
    };
}
pub(super) use template;

pub trait HtmlTemplate {
    const TEMPLATE: &'static str;
    const SOURCE: &'static str;

    fn register(env: &mut Environment<'_>) -> Result<(), minijinja::Error> {
        env.add_template(Self::TEMPLATE, Self::SOURCE)
    }
}

pub trait HtmlPage: Sized + Serialize + HtmlTemplate {
    fn render_html(self, env: &Environment<'_>) -> Result<String, minijinja::Error> {
        env.get_template(Self::TEMPLATE)?.render(Serde(self))
    }
}

impl<T: HtmlTemplate + Serialize> HtmlPage for T {}

pub struct BaseLayout;

impl HtmlTemplate for BaseLayout {
    const TEMPLATE: &'static str = "base.html";
    const SOURCE: &'static str = template!("base.html");
}

pub struct ExampleMacro;

impl HtmlTemplate for ExampleMacro {
    const TEMPLATE: &'static str = "macro/example.html";
    const SOURCE: &'static str = template!("macro/example.html");
}
