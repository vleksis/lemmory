use minijinja::Environment;
use minijinja::context;
use minijinja::value::Serde;
use serde::Serialize;

use crate::highlighted_text::TextPart;
use crate::vocabulary::Pos;
use crate::vocabulary::SenseView;
use crate::vocabulary::Vocabulary;

#[derive(Debug, Serialize)]
#[serde(tag = "kind", content = "text", rename_all = "snake_case")]
pub enum RenderedText<'a> {
    Regular(&'a str),
    Strong(&'a str),
    Gap,
}

impl<'a> RenderedText<'a> {
    fn strong(part: &'a TextPart) -> Self {
        match part {
            TextPart::Text(text) => Self::Regular(text),
            TextPart::Highlight(text) => Self::Strong(text),
        }
    }

    fn gap(part: &'a TextPart) -> Self {
        match part {
            TextPart::Text(text) => Self::Regular(text),
            TextPart::Highlight(_) => Self::Gap,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct SenseCardFull<'a> {
    pub term: &'a str,
    pub pronunciation: &'a str,
    pub pos: Pos,
    pub definition: &'a str,
    pub examples: Vec<Vec<RenderedText<'a>>>,
}

impl<'a> From<SenseView<'a>> for SenseCardFull<'a> {
    fn from(sense: SenseView<'a>) -> Self {
        Self {
            term: sense.term,
            pronunciation: sense.pronunciation,
            pos: sense.pos,
            definition: sense.definition,
            examples: sense
                .examples
                .iter()
                .map(|example| example.parts().iter().map(RenderedText::strong).collect())
                .collect(),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct SenseCardRecognition<'a> {
    pub term: &'a str,
    pub pronunciation: &'a str,
    pub pos: Pos,
}

impl<'a> From<SenseView<'a>> for SenseCardRecognition<'a> {
    fn from(sense: SenseView<'a>) -> Self {
        Self {
            term: sense.term,
            pronunciation: sense.pronunciation,
            pos: sense.pos,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct SenseCardRecognitionWithExamples<'a> {
    pub term: &'a str,
    pub pronunciation: &'a str,
    pub pos: Pos,
    pub examples: Vec<Vec<RenderedText<'a>>>,
}

impl<'a> From<SenseView<'a>> for SenseCardRecognitionWithExamples<'a> {
    fn from(sense: SenseView<'a>) -> Self {
        Self {
            term: sense.term,
            pronunciation: sense.pronunciation,
            pos: sense.pos,
            examples: sense
                .examples
                .iter()
                .map(|example| example.parts().iter().map(RenderedText::strong).collect())
                .collect(),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct SenseCardCloze<'a> {
    pub term: &'a str,
    pub pronunciation: &'a str,
    pub pos: Pos,
    pub definition: &'a str,
    pub examples: Vec<Vec<RenderedText<'a>>>,
}

impl<'a> From<SenseView<'a>> for SenseCardCloze<'a> {
    fn from(sense: SenseView<'a>) -> Self {
        Self {
            term: sense.term,
            pronunciation: sense.pronunciation,
            pos: sense.pos,
            definition: sense.definition,
            examples: sense
                .examples
                .iter()
                .map(|example| example.parts().iter().map(RenderedText::gap).collect())
                .collect(),
        }
    }
}

pub fn render_html(vocabulary: &Vocabulary) -> Result<String, minijinja::Error> {
    let mut env = Environment::new();

    env.add_template(
        "vocabulary.html",
        include_str!("../templates/vocabulary.html"),
    )?;

    env.get_template("vocabulary.html")?
        .render(context!(entries => Serde(vocabulary.entries())))
}
