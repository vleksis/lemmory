use serde::Serialize;

use crate::example::ExamplePart;
use crate::example::ExampleText;

#[derive(Debug, Serialize)]
#[serde(tag = "kind", content = "text", rename_all = "snake_case")]
pub(super) enum RenderedText<'a> {
    Regular(&'a str),
    Strong(&'a str),
    Gap,
}

pub(super) fn highlighted_examples(examples: &[ExampleText]) -> Vec<Vec<RenderedText<'_>>> {
    render_examples(examples, RenderedText::Strong)
}

pub(super) fn cloze_examples(examples: &[ExampleText]) -> Vec<Vec<RenderedText<'_>>> {
    render_examples(examples, |_| RenderedText::Gap)
}

fn render_examples<'a>(
    examples: &'a [ExampleText],
    highlight: impl Fn(&'a str) -> RenderedText<'a>,
) -> Vec<Vec<RenderedText<'a>>> {
    examples
        .iter()
        .map(|example| {
            example
                .parts()
                .iter()
                .map(|part| match part {
                    ExamplePart::Text(text) => RenderedText::Regular(text),
                    ExamplePart::Highlight(text) => highlight(text),
                })
                .collect()
        })
        .collect()
}
