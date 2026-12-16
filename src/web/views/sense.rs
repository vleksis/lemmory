use minijinja::Environment;
use serde::Deserialize;
use serde::Serialize;

use super::examples::RenderedText;
use super::examples::cloze_examples;
use super::examples::highlighted_examples;
use crate::note::Pos;
use crate::note::WordSenseView;
use crate::web::templates::HtmlPage;
use crate::web::templates::HtmlTemplate;
use crate::web::templates::template;

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SenseCardKind {
    #[default]
    Full,
    Recognition,
    RecognitionWithExamples,
    Cloze,
}

#[derive(Debug, Serialize)]
pub struct SenseCardFull<'a> {
    term: &'a str,
    pronunciation: &'a str,
    pos: Pos,
    definition: &'a str,
    examples: Vec<Vec<RenderedText<'a>>>,
}

impl HtmlTemplate for SenseCardFull<'_> {
    const TEMPLATE: &'static str = "sense-full.html";
    const SOURCE: &'static str = template!("sense-full.html");
}

impl<'a> From<WordSenseView<'a>> for SenseCardFull<'a> {
    fn from(sense: WordSenseView<'a>) -> Self {
        Self {
            term: sense.term,
            pronunciation: sense.pronunciation,
            pos: sense.pos,
            definition: sense.definition,
            examples: highlighted_examples(sense.examples),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct SenseCardRecognition<'a> {
    term: &'a str,
    pronunciation: &'a str,
    pos: Pos,
}

impl HtmlTemplate for SenseCardRecognition<'_> {
    const TEMPLATE: &'static str = "sense-recognition.html";
    const SOURCE: &'static str = template!("sense-recognition.html");
}

impl<'a> From<WordSenseView<'a>> for SenseCardRecognition<'a> {
    fn from(sense: WordSenseView<'a>) -> Self {
        Self {
            term: sense.term,
            pronunciation: sense.pronunciation,
            pos: sense.pos,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct SenseCardRecognitionWithExamples<'a> {
    term: &'a str,
    pronunciation: &'a str,
    pos: Pos,
    examples: Vec<Vec<RenderedText<'a>>>,
}

impl HtmlTemplate for SenseCardRecognitionWithExamples<'_> {
    const TEMPLATE: &'static str = "sense-recognition-with-examples.html";
    const SOURCE: &'static str = template!("sense-recognition-with-examples.html");
}

impl<'a> From<WordSenseView<'a>> for SenseCardRecognitionWithExamples<'a> {
    fn from(sense: WordSenseView<'a>) -> Self {
        Self {
            term: sense.term,
            pronunciation: sense.pronunciation,
            pos: sense.pos,
            examples: highlighted_examples(sense.examples),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct SenseCardCloze<'a> {
    term: &'a str,
    pronunciation: &'a str,
    pos: Pos,
    definition: &'a str,
    examples: Vec<Vec<RenderedText<'a>>>,
}

impl HtmlTemplate for SenseCardCloze<'_> {
    const TEMPLATE: &'static str = "sense-cloze.html";
    const SOURCE: &'static str = template!("sense-cloze.html");
}

impl<'a> From<WordSenseView<'a>> for SenseCardCloze<'a> {
    fn from(sense: WordSenseView<'a>) -> Self {
        Self {
            term: sense.term,
            pronunciation: sense.pronunciation,
            pos: sense.pos,
            definition: sense.definition,
            examples: cloze_examples(sense.examples),
        }
    }
}

pub fn render_sense_html(
    env: &Environment<'_>,
    sense: WordSenseView<'_>,
    kind: SenseCardKind,
) -> Result<String, minijinja::Error> {
    match kind {
        SenseCardKind::Full => SenseCardFull::from(sense).render_html(env),
        SenseCardKind::Recognition => SenseCardRecognition::from(sense).render_html(env),
        SenseCardKind::RecognitionWithExamples => {
            SenseCardRecognitionWithExamples::from(sense).render_html(env)
        }
        SenseCardKind::Cloze => SenseCardCloze::from(sense).render_html(env),
    }
}
