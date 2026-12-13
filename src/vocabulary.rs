use std::fmt;

use serde::Deserialize;
use serde::Serialize;
use uuid::Uuid;

use crate::example::ExampleText;

#[derive(Debug, Clone)]
pub struct Vocabulary {
    entries: Vec<Entry>,
}

impl IntoIterator for Vocabulary {
    type Item = Entry;
    type IntoIter = std::vec::IntoIter<Entry>;

    fn into_iter(self) -> Self::IntoIter {
        self.entries.into_iter()
    }
}

impl<'a> IntoIterator for &'a Vocabulary {
    type Item = &'a Entry;
    type IntoIter = std::slice::Iter<'a, Entry>;

    fn into_iter(self) -> Self::IntoIter {
        self.entries.iter()
    }
}

impl Vocabulary {
    pub(crate) fn from_entries(entries: Vec<Entry>) -> Self {
        Self { entries }
    }

    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    pub fn get_entry(&self, id: EntryId) -> Option<&Entry> {
        self.entries.iter().find(|entry| entry.id == id)
    }

    pub fn get_sense(&self, id: SenseId) -> Option<SenseView<'_>> {
        self.entries
            .iter()
            .flat_map(Entry::sense_views)
            .find(|sense| sense.id == id)
    }
}

#[derive(Debug, Serialize, Clone)]
pub struct Entry {
    schema: Schema,
    id: EntryId,
    term: String,
    pronunciation: String,
    senses: Vec<Sense>,
}

impl Entry {
    pub(crate) fn from_validated(
        schema: Schema,
        id: EntryId,
        term: String,
        pronunciation: String,
        senses: Vec<Sense>,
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

    pub fn sense_views(&self) -> impl Iterator<Item = SenseView<'_>> {
        self.senses.iter().map(|s| SenseView {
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct EntryId(Uuid);

impl From<Uuid> for EntryId {
    fn from(id: Uuid) -> Self {
        Self(id)
    }
}

impl fmt::Display for EntryId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    Serialize,
    Deserialize,
    strum::EnumString,
    strum::IntoStaticStr,
    strum::Display,
    strum::VariantNames,
)]
pub enum Schema {
    #[serde(rename = "vocabulary/v1")]
    #[strum(serialize = "vocabulary/v1")]
    V1,
}

#[derive(Debug, Serialize, Clone)]
pub struct Sense {
    id: SenseId,
    pos: Pos,
    definition: String,
    cue: Option<String>,
    examples: Vec<ExampleText>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct SenseId(Uuid);

impl From<Uuid> for SenseId {
    fn from(id: Uuid) -> Self {
        Self(id)
    }
}

impl Sense {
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

impl fmt::Display for SenseId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct SenseView<'a> {
    pub id: SenseId,
    pub term: &'a str,
    pub pronunciation: &'a str,
    pub pos: Pos,
    pub definition: &'a str,
    pub cue: Option<&'a str>,
    pub examples: &'a [ExampleText],
}

#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    Serialize,
    Deserialize,
    strum::EnumString,
    strum::Display,
    strum::IntoStaticStr,
    strum::VariantNames,
)]
#[serde(rename_all = "lowercase")]
#[strum(serialize_all = "lowercase")]
pub enum Pos {
    Noun,
    Verb,
    Adverb,
    Adjective,
    Pronoun,
    Conjunction,
    Preposition,
    Numeral,
}
