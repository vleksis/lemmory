use minijinja::Environment;
use minijinja::context;
use minijinja::value::Serde;

use crate::vocabulary::Vocabulary;

pub fn render_html(vocabulary: &Vocabulary) -> Result<String, minijinja::Error> {
    let mut env = Environment::new();

    env.add_template(
        "vocabulary.html",
        include_str!("../templates/vocabulary.html"),
    )?;

    env.get_template("vocabulary.html")?
        .render(context!(entries => Serde(vocabulary.entries())))
}
