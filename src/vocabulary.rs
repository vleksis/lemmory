use std::fmt;

use serde::Deserialize;
use serde::Serialize;
use uuid::Uuid;

use crate::highlighted_text::HighlightedText;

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

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Schema(String);

impl Schema {
    pub fn v1() -> Self {
        Self("vocabulary/v1".to_owned())
    }
}

#[derive(Debug, Serialize, Clone)]
pub struct Sense {
    id: SenseId,
    pos: Pos,
    definition: String,
    cue: Option<String>,
    examples: Vec<HighlightedText>,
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
        examples: Vec<HighlightedText>,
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
    pub examples: &'a [HighlightedText],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Pos {
    Noun,
    Verb,
    Adverb,
    Adjective,
}

impl Pos {
    pub(crate) fn parse(value: &str) -> Option<Self> {
        match value {
            "noun" => Some(Self::Noun),
            "verb" => Some(Self::Verb),
            "adjective" => Some(Self::Adjective),
            "adverb" => Some(Self::Adverb),
            _ => None,
        }
    }
}

impl fmt::Display for Pos {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Pos::Noun => "noun",
            Pos::Verb => "verb",
            Pos::Adverb => "adverb",
            Pos::Adjective => "adjective",
        };

        s.fmt(f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::parse_fixture;

    #[test]
    fn read_entry_parses_valid_yaml() {
        let entry = parse_fixture("entry.yaml").unwrap().into_entry().unwrap();

        assert_eq!(entry.term, "light");
        assert_eq!(entry.senses.len(), 2);
    }

    #[test]
    fn parse_entry_preserves_yaml_fields() {
        let entry = parse_fixture("entry.yaml").unwrap().into_entry().unwrap();

        assert_eq!(entry.schema.0, "vocabulary/v1");
        assert_eq!(
            entry.id.0.to_string(),
            "00000000-0000-4000-8000-000000000001"
        );
        assert_eq!(entry.term, "light");
        assert_eq!(entry.pronunciation, "/laɪt/");
        assert_eq!(entry.senses.len(), 2);

        let expected_senses = [
            (
                "00000000-0000-4000-8000-000000000002",
                "noun",
                "Something that makes things visible.",
                ["Turn on the {{light}}.", "The {{light}} is bright."],
            ),
            (
                "00000000-0000-4000-8000-000000000003",
                "adjective",
                "Not heavy.",
                ["This bag is {{light}}.", "Pack {{light}} clothes."],
            ),
        ];

        for (sense, (id, pos, definition, examples)) in entry.senses.iter().zip(expected_senses) {
            assert_eq!(sense.id.0.to_string(), id);
            assert_eq!(sense.pos.to_string(), pos);
            assert_eq!(sense.definition, definition);
            assert_eq!(
                sense
                    .examples
                    .iter()
                    .map(HighlightedText::to_markup)
                    .collect::<Vec<_>>(),
                examples,
            );
        }
    }
}
