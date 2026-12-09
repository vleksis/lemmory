use serde::Serialize;

use super::examples::RenderedText;
use super::examples::highlighted_examples;
use crate::Entry;
use crate::vocabulary::Pos;
use crate::vocabulary::SenseId;
use crate::vocabulary::SenseView;
use crate::web::templates::HtmlTemplate;
use crate::web::templates::template;

#[derive(Debug, Serialize)]
pub struct EntryCard<'a> {
    term: &'a str,
    pronunciation: &'a str,
    senses: Vec<EntryCardSense<'a>>,
}

#[derive(Debug, Serialize)]
struct EntryCardSense<'a> {
    id: SenseId,
    pos: Pos,
    definition: &'a str,
    examples: Vec<Vec<RenderedText<'a>>>,
}

impl<'a> From<SenseView<'a>> for EntryCardSense<'a> {
    fn from(sense: SenseView<'a>) -> Self {
        Self {
            id: sense.id,
            pos: sense.pos,
            definition: sense.definition,
            examples: highlighted_examples(sense.examples),
        }
    }
}

impl HtmlTemplate for EntryCard<'_> {
    const TEMPLATE: &'static str = "entry.html";
    const SOURCE: &'static str = template!("entry.html");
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
