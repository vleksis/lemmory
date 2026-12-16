use serde::Serialize;

use crate::ExampleText;

use super::EntryId;
use super::Pos;
use super::Schema;
use super::SenseId;

#[derive(Debug, Serialize, Clone)]
pub struct Word {
    schema: Schema,
    id: EntryId,
    term: String,
    pronunciation: String,
    senses: Vec<WordSense>,
}

impl Word {
    pub(crate) fn from_validated(
        schema: Schema,
        id: EntryId,
        term: String,
        pronunciation: String,
        senses: Vec<WordSense>,
    ) -> Self {
        Self {
            schema,
            id,
            term,
            pronunciation,
            senses,
        }
    }

    pub fn id(&self) -> EntryId {
        self.id
    }

    pub fn term(&self) -> &str {
        &self.term
    }

    pub fn pronunciation(&self) -> &str {
        &self.pronunciation
    }

    pub fn sense_views(&self) -> impl Iterator<Item = WordSenseView<'_>> {
        self.senses.iter().map(|s| WordSenseView {
            id: s.id,
            term: &self.term,
            pronunciation: &self.pronunciation,
            pos: s.pos,
            definition: &s.definition,
            cue: s.cue.as_deref(),
            examples: &s.examples,
        })
    }
}

#[derive(Debug, Serialize, Clone)]
pub struct WordSense {
    id: SenseId,
    pos: Pos,
    definition: String,
    cue: Option<String>,
    examples: Vec<ExampleText>,
}

impl WordSense {
    pub(crate) fn from_validated(
        id: SenseId,
        pos: Pos,
        definition: String,
        cue: Option<String>,
        examples: Vec<ExampleText>,
    ) -> Self {
        Self {
            id,
            pos,
            definition,
            cue,
            examples,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct WordSenseView<'a> {
    pub id: SenseId,
    pub term: &'a str,
    pub pronunciation: &'a str,
    pub pos: Pos,
    pub definition: &'a str,
    pub cue: Option<&'a str>,
    pub examples: &'a [ExampleText],
}
