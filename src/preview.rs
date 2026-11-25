use minijinja::Environment;
use minijinja::UndefinedBehavior;
use minijinja::context;
use minijinja::value::Serde;
use serde::Deserialize;
use serde::Serialize;

use crate::Entry;
use crate::highlighted_text::TextPart;
use crate::vocabulary::EntryId;
use crate::vocabulary::Pos;
use crate::vocabulary::SenseId;
use crate::vocabulary::SenseView;
use crate::vocabulary::Vocabulary;

const VOCABULARY_INDEX_TEMPLATE: &str = "vocabulary-index.html";

pub fn create_env() -> Result<Environment<'static>, minijinja::Error> {
    let mut env = Environment::new();
    env.set_undefined_behavior(UndefinedBehavior::Strict);

    env.add_template("base.html", include_str!("../templates/base.html"))?;

    env.add_template(
        VOCABULARY_INDEX_TEMPLATE,
        include_str!("../templates/vocabulary-index.html"),
    )?;

    env.add_template(EntryCard::TEMPLATE, include_str!("../templates/entry.html"))?;

    env.add_template(
        "macro/example.html",
        include_str!("../templates/macro/example.html"),
    )?;
    env.add_template(
        SenseCardFull::TEMPLATE,
        include_str!("../templates/sense-full.html"),
    )?;
    env.add_template(
        SenseCardRecognition::TEMPLATE,
        include_str!("../templates/sense-recognition.html"),
    )?;
    env.add_template(
        SenseCardRecognitionWithExamples::TEMPLATE,
        include_str!("../templates/sense-recognition-with-examples.html"),
    )?;
    env.add_template(
        SenseCardCloze::TEMPLATE,
        include_str!("../templates/sense-cloze.html"),
    )?;

    Ok(env)
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SenseCardKind {
    #[default]
    Full,
    Recognition,
    RecognitionWithExamples,
    Cloze,
}

pub trait HtmlCard: Serialize {
    const TEMPLATE: &'static str;

    fn render_html(&self, env: &Environment<'_>) -> Result<String, minijinja::Error> {
        env.get_template(Self::TEMPLATE)?
            .render(context!(card => Serde(self)))
    }
}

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

impl HtmlCard for SenseCardFull<'_> {
    const TEMPLATE: &'static str = "sense-full.html";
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

impl HtmlCard for SenseCardRecognition<'_> {
    const TEMPLATE: &'static str = "sense-recognition.html";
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

impl HtmlCard for SenseCardRecognitionWithExamples<'_> {
    const TEMPLATE: &'static str = "sense-recognition-with-examples.html";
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

impl HtmlCard for SenseCardCloze<'_> {
    const TEMPLATE: &'static str = "sense-cloze.html";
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

pub fn render_sense_html(
    env: &Environment<'_>,
    sense: SenseView<'_>,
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

#[derive(Debug, Serialize)]
pub struct EntryCard<'a> {
    pub term: &'a str,
    pub pronunciation: &'a str,
    pub senses: Vec<EntryCardSense<'a>>,
}

#[derive(Debug, Serialize)]
pub struct EntryCardSense<'a> {
    pub id: SenseId,
    pub pos: Pos,
    pub definition: &'a str,
    pub examples: Vec<Vec<RenderedText<'a>>>,
}

impl<'a> From<SenseView<'a>> for EntryCardSense<'a> {
    fn from(sense: SenseView<'a>) -> Self {
        Self {
            id: sense.id,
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

impl HtmlCard for EntryCard<'_> {
    const TEMPLATE: &'static str = "entry.html";
}

impl<'a> From<&'a Entry> for EntryCard<'a> {
    fn from(value: &'a Entry) -> Self {
        Self {
            term: value.term(),
            pronunciation: value.pronunciation(),
            senses: value.sense_views().map(EntryCardSense::from).collect(),
        }
    }
}

#[derive(Serialize)]
struct VocabularyIndexRow<'a> {
    id: EntryId,
    term: &'a str,
}

pub(crate) fn render_vocabulary_index_html(
    env: &Environment<'_>,
    vocabulary: &Vocabulary,
) -> Result<String, minijinja::Error> {
    let mut entries: Vec<_> = vocabulary
        .entries()
        .iter()
        .map(|entry| VocabularyIndexRow {
            id: entry.id(),
            term: entry.term(),
        })
        .collect();
    entries.sort_by_cached_key(|entry| entry.term.to_lowercase());

    env.get_template(VOCABULARY_INDEX_TEMPLATE)?
        .render(context!(entries => Serde(entries)))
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
