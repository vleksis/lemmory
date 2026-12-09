use minijinja::Environment;
use minijinja::UndefinedBehavior;
use minijinja::value::Serde;
use serde::Deserialize;
use serde::Serialize;

use crate::Entry;
use crate::example::ExamplePart;
use crate::vocabulary::EntryId;
use crate::vocabulary::Pos;
use crate::vocabulary::SenseId;
use crate::vocabulary::SenseView;
use crate::vocabulary::Vocabulary;

pub fn create_env() -> Result<Environment<'static>, minijinja::Error> {
    let mut env = Environment::new();
    env.set_undefined_behavior(UndefinedBehavior::Strict);

    BaseLayout::register(&mut env)?;
    ExampleMacro::register(&mut env)?;

    VocabularyIndex::register(&mut env)?;
    EntryCard::register(&mut env)?;
    SenseCardFull::register(&mut env)?;
    SenseCardRecognition::register(&mut env)?;
    SenseCardRecognitionWithExamples::register(&mut env)?;
    SenseCardCloze::register(&mut env)?;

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

struct BaseLayout;

impl HtmlTemplate for BaseLayout {
    const TEMPLATE: &'static str = "base.html";
    const SOURCE: &'static str = include_str!("../../templates/base.html");
}

struct ExampleMacro;

impl HtmlTemplate for ExampleMacro {
    const TEMPLATE: &'static str = "macro/example.html";
    const SOURCE: &'static str = include_str!("../../templates/macro/example.html");
}

#[derive(Debug, Serialize)]
#[serde(tag = "kind", content = "text", rename_all = "snake_case")]
pub enum RenderedText<'a> {
    Regular(&'a str),
    Strong(&'a str),
    Gap,
}

impl<'a> RenderedText<'a> {
    fn strong(part: &'a ExamplePart) -> Self {
        match part {
            ExamplePart::Text(text) => Self::Regular(text),
            ExamplePart::Highlight(text) => Self::Strong(text),
        }
    }

    fn gap(part: &'a ExamplePart) -> Self {
        match part {
            ExamplePart::Text(text) => Self::Regular(text),
            ExamplePart::Highlight(_) => Self::Gap,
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

impl HtmlTemplate for SenseCardFull<'_> {
    const TEMPLATE: &'static str = "sense-full.html";
    const SOURCE: &'static str = include_str!("../../templates/sense-full.html");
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

impl HtmlTemplate for SenseCardRecognition<'_> {
    const TEMPLATE: &'static str = "sense-recognition.html";
    const SOURCE: &'static str = include_str!("../../templates/sense-recognition.html");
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

impl HtmlTemplate for SenseCardRecognitionWithExamples<'_> {
    const TEMPLATE: &'static str = "sense-recognition-with-examples.html";
    const SOURCE: &'static str =
        include_str!("../../templates/sense-recognition-with-examples.html");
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

impl HtmlTemplate for SenseCardCloze<'_> {
    const TEMPLATE: &'static str = "sense-cloze.html";
    const SOURCE: &'static str = include_str!("../../templates/sense-cloze.html");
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

impl HtmlTemplate for EntryCard<'_> {
    const TEMPLATE: &'static str = "entry.html";
    const SOURCE: &'static str = include_str!("../../templates/entry.html");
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
pub(super) struct VocabularyIndex<'a> {
    entries: Vec<VocabularyIndexRow<'a>>,
}

#[derive(Serialize)]
struct VocabularyIndexRow<'a> {
    id: EntryId,
    term: &'a str,
}

impl HtmlTemplate for VocabularyIndex<'_> {
    const TEMPLATE: &'static str = "vocabulary-index.html";
    const SOURCE: &'static str = include_str!("../../templates/vocabulary-index.html");
}

impl<'a> From<&'a Vocabulary> for VocabularyIndex<'a> {
    fn from(vocabulary: &'a Vocabulary) -> Self {
        let mut entries: Vec<_> = vocabulary
            .entries()
            .iter()
            .map(|entry| VocabularyIndexRow {
                id: entry.id(),
                term: entry.term(),
            })
            .collect();
        entries.sort_by_cached_key(|entry| entry.term.to_lowercase());

        Self { entries }
    }
}
