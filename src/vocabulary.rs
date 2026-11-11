use std::collections::HashSet;
use std::fmt;

use serde::Deserialize;
use serde::Serialize;
use uuid::Uuid;

use crate::highlighted_text::HighlightedText;
use crate::validation::ValidationError;

#[derive(Debug)]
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
}

#[derive(Debug, Serialize)]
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

    pub(crate) fn sense_views(&self) -> impl Iterator<Item = SenseView<'_>> {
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

impl fmt::Display for EntryId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Schema(String);

#[derive(Debug, Serialize)]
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

pub fn validate_ids(entries: &[Entry]) -> Result<(), ValidationError> {
    let mut entry_ids = HashSet::new();
    for entry in entries {
        if !entry_ids.insert(entry.id) {
            return Err(ValidationError::DuplicateEntryId { id: entry.id });
        }
    }

    let mut sense_ids = HashSet::new();
    for sense in entries.iter().flat_map(|entry| &entry.senses) {
        if !sense_ids.insert(sense.id) {
            return Err(ValidationError::DuplicateSenseId { id: sense.id });
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::parse_fixture;
    use crate::test_support::parse_fixtures;

    #[test]
    fn read_entry_parses_valid_yaml() {
        let entry = parse_fixture("entry.yaml").unwrap();

        assert_eq!(entry.term, "light");
        assert_eq!(entry.senses.len(), 2);
    }

    #[test]
    fn parse_entry_preserves_yaml_fields() {
        let entry = parse_fixture("entry.yaml").unwrap();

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

    #[test]
    fn validate_ids_accepts_unique_ids() {
        let entries = parse_fixtures(&["valid-entries"]).unwrap();
        assert!(
            entries.len() >= 2,
            "Unique ids should be checked with multiple files"
        );
        validate_ids(&entries).unwrap();
    }

    #[test]
    fn validate_ids_rejects_duplicate_entry_ids() {
        let entries = parse_fixtures(&["malformed-duplicate-entry-ids"]).unwrap();
        let duplicate_id =
            EntryId(Uuid::parse_str("00000000-0000-4000-8000-000000000001").unwrap());

        assert_eq!(
            validate_ids(&entries),
            Err(ValidationError::DuplicateEntryId { id: duplicate_id }),
        );
    }

    #[test]
    fn validate_ids_rejects_duplicate_sense_ids_within_entry() {
        let entry = parse_fixture("malformed-duplicate-sense-ids-within-entry.yaml").unwrap();
        let duplicate_id =
            SenseId(Uuid::parse_str("00000000-0000-4000-8000-000000000002").unwrap());

        assert_eq!(
            validate_ids(&[entry]),
            Err(ValidationError::DuplicateSenseId { id: duplicate_id }),
        );
    }

    #[test]
    fn validate_ids_rejects_duplicate_sense_ids_across_entries() {
        let entries = parse_fixtures(&["malformed-duplicate-sense-ids-across-entries"]).unwrap();
        let duplicate_id =
            SenseId(Uuid::parse_str("00000000-0000-4000-8000-000000000002").unwrap());

        assert_eq!(
            validate_ids(&entries),
            Err(ValidationError::DuplicateSenseId { id: duplicate_id }),
        );
    }
}
