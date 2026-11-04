use minijinja::Environment;
use minijinja::context;
use minijinja::value::Serde;

use crate::vocabulary::Entry;

pub fn render_entry(entry: &Entry) -> Result<String, minijinja::Error> {
    let mut env = Environment::new();

    env.add_template("entry.html", include_str!("../templates/entry.html"))?;

    env.get_template("entry.html")?
        .render(context!(entry => Serde(entry)))
}
