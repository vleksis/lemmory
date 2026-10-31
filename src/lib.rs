use std::collections::HashSet;
use std::fmt;
use std::fmt::Write;

use miette::Diagnostic;
use minijinja::Environment;
use minijinja::context;
use minijinja::value::Serde;
use serde::Deserialize;
use serde::Serialize;
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    schema: Schema,
    id: EntryId,
    term: String,
    pronunciation: String,
    senses: Vec<Sense>,
}

impl Entry {
    pub fn sense_views(&self) -> impl Iterator<Item = SenseView<'_>> {
        self.senses.iter().map(|s| SenseView {
            id: s.id,
            term: &self.term,
            pronunciation: &self.pronunciation,
            pos: s.pos,
            definition: &s.definition,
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

#[derive(Debug, Serialize, Deserialize)]
pub struct Sense {
    id: SenseId,
    pos: Pos,
    definition: String,
    examples: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct SenseId(Uuid);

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
    pub examples: &'a [String],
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

#[derive(Debug, Error, Diagnostic)]
pub enum ParseEntryError {
    #[error("Failed to parse entry YAML")]
    Yaml(#[from] serde_saphyr::Error),
    #[error(transparent)]
    Validation(#[from] ValidationError),
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ValidationError {
    #[error("Term should be trimmed")]
    UntrimmedTerm,
    #[error("Term cannot be empty")]
    EmptyTerm,
    #[error("Entry must have at least 1 sense")]
    EmptySenses,
    #[error("Definition for sense {sense_id} should be trimmed")]
    UntrimmedDefinition { sense_id: SenseId },
    #[error("Definition for sense {sense_id} cannot be empty")]
    EmptyDefinition { sense_id: SenseId },
    #[error("Duplicate entry ID: {id}")]
    DuplicateEntryId { id: EntryId },
    #[error("Duplicate sense ID: {id}")]
    DuplicateSenseId { id: SenseId },
}

fn validate_entry(entry: &Entry) -> Result<(), ValidationError> {
    if entry.term.trim() != entry.term {
        return Err(ValidationError::UntrimmedTerm);
    }

    if entry.term.is_empty() {
        return Err(ValidationError::EmptyTerm);
    }

    if entry.senses.is_empty() {
        return Err(ValidationError::EmptySenses);
    }

    for sense in &entry.senses {
        validate_sense(sense)?;
    }

    Ok(())
}

fn validate_sense(sense: &Sense) -> Result<(), ValidationError> {
    if sense.definition.trim() != sense.definition {
        return Err(ValidationError::UntrimmedDefinition { sense_id: sense.id });
    }

    if sense.definition.is_empty() {
        return Err(ValidationError::EmptyDefinition { sense_id: sense.id });
    }

    Ok(())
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

pub fn get_entry(bytes: &[u8]) -> Result<Entry, ParseEntryError> {
    let entry: Entry = serde_saphyr::from_slice(bytes)?;
    validate_entry(&entry)?;

    Ok(entry)
}

pub fn render_entry(entry: &Entry) -> Result<String, minijinja::Error> {
    let mut env = Environment::new();

    env.add_template("entry.html", include_str!("../templates/entry.html"))?;

    env.get_template("entry.html")?
        .render(context!(entry => Serde(entry)))
}

pub fn export_tsv<'a>(senses: impl IntoIterator<Item = SenseView<'a>>) -> String {
    let mut result = String::new();

    for s in senses {
        writeln!(
            result,
            "{}\t{}\t{}\t{}\t{}",
            s.id, s.term, s.pronunciation, s.pos, s.definition,
        )
        .unwrap();
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn get_entry_preserves_yaml_fields() {
        let yaml = include_str!("../tests/fixtures/entry.yaml");
        let entry = get_entry(yaml.as_bytes()).unwrap();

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
            assert_eq!(sense.examples, examples);
        }
    }

    #[test]
    fn get_entry_rejects_malformed_yaml() {
        let yaml = include_str!("../tests/fixtures/malformed-yaml.yaml");
        let error = get_entry(yaml.as_bytes()).unwrap_err();

        assert!(matches!(&error, ParseEntryError::Yaml(_)), "{error:?}");
    }

    #[test]
    fn get_entry_rejects_invalid_entry_id() {
        let yaml = include_str!("../tests/fixtures/malformed-entry-id.yaml");
        let error = get_entry(yaml.as_bytes()).unwrap_err();

        assert!(matches!(&error, ParseEntryError::Yaml(_)), "{error:?}");
    }

    #[test]
    fn get_entry_rejects_invalid_sense_id() {
        let yaml = include_str!("../tests/fixtures/malformed-sense-id.yaml");
        let error = get_entry(yaml.as_bytes()).unwrap_err();

        assert!(matches!(&error, ParseEntryError::Yaml(_)), "{error:?}");
    }

    #[test]
    fn get_entry_rejects_missing_pronunciation() {
        let yaml = include_str!("../tests/fixtures/malformed-missing-pronunciation.yaml");
        let error = get_entry(yaml.as_bytes()).unwrap_err();

        assert!(matches!(&error, ParseEntryError::Yaml(_)), "{error:?}");
    }

    #[test]
    fn get_entry_rejects_unknown_field() {
        let yaml = include_str!("../tests/fixtures/malformed-unknown-field.yaml");
        let error = get_entry(yaml.as_bytes()).unwrap_err();

        assert!(matches!(&error, ParseEntryError::Yaml(_)), "{error:?}");
    }

    #[test]
    fn get_entry_rejects_empty_term() {
        let yaml = include_str!("../tests/fixtures/malformed-empty-term.yaml");
        let error = get_entry(yaml.as_bytes()).unwrap_err();

        assert!(
            matches!(
                &error,
                ParseEntryError::Validation(ValidationError::EmptyTerm)
            ),
            "{error:?}",
        );
    }

    #[test]
    fn get_entry_rejects_leading_term_whitespace() {
        let yaml = include_str!("../tests/fixtures/malformed-leading-term-whitespace.yaml");
        let error = get_entry(yaml.as_bytes()).unwrap_err();

        assert!(
            matches!(
                &error,
                ParseEntryError::Validation(ValidationError::UntrimmedTerm)
            ),
            "{error:?}",
        );
    }

    #[test]
    fn get_entry_rejects_trailing_term_whitespace() {
        let yaml = include_str!("../tests/fixtures/malformed-trailing-term-whitespace.yaml");
        let error = get_entry(yaml.as_bytes()).unwrap_err();

        assert!(
            matches!(
                &error,
                ParseEntryError::Validation(ValidationError::UntrimmedTerm)
            ),
            "{error:?}",
        );
    }

    #[test]
    fn get_entry_rejects_empty_senses() {
        let yaml = include_str!("../tests/fixtures/malformed-empty-senses.yaml");
        let error = get_entry(yaml.as_bytes()).unwrap_err();

        assert!(
            matches!(
                &error,
                ParseEntryError::Validation(ValidationError::EmptySenses)
            ),
            "{error:?}",
        );
    }

    #[test]
    fn get_entry_rejects_empty_definition() {
        let yaml = include_str!("../tests/fixtures/malformed-empty-definition.yaml");
        let error = get_entry(yaml.as_bytes()).unwrap_err();
        let expected_id = SenseId(Uuid::parse_str("00000000-0000-4000-8000-000000000002").unwrap());

        assert!(
            matches!(
                &error,
                ParseEntryError::Validation(ValidationError::EmptyDefinition { sense_id })
                    if *sense_id == expected_id
            ),
            "{error:?}",
        );
    }

    #[test]
    fn get_entry_rejects_leading_definition_whitespace() {
        let yaml = include_str!("../tests/fixtures/malformed-leading-definition-whitespace.yaml");
        let error = get_entry(yaml.as_bytes()).unwrap_err();
        let expected_id = SenseId(Uuid::parse_str("00000000-0000-4000-8000-000000000002").unwrap());

        assert!(
            matches!(
                &error,
                ParseEntryError::Validation(ValidationError::UntrimmedDefinition { sense_id })
                    if *sense_id == expected_id
            ),
            "{error:?}",
        );
    }

    #[test]
    fn get_entry_rejects_trailing_definition_whitespace() {
        let yaml = include_str!("../tests/fixtures/malformed-trailing-definition-whitespace.yaml");
        let error = get_entry(yaml.as_bytes()).unwrap_err();
        let expected_id = SenseId(Uuid::parse_str("00000000-0000-4000-8000-000000000002").unwrap());

        assert!(
            matches!(
                &error,
                ParseEntryError::Validation(ValidationError::UntrimmedDefinition { sense_id })
                    if *sense_id == expected_id
            ),
            "{error:?}",
        );
    }

    #[test]
    fn get_entry_rejects_empty_second_definition() {
        let yaml = include_str!("../tests/fixtures/malformed-empty-second-definition.yaml");
        let error = get_entry(yaml.as_bytes()).unwrap_err();
        let expected_id = SenseId(Uuid::parse_str("00000000-0000-4000-8000-000000000003").unwrap());

        assert!(
            matches!(
                &error,
                ParseEntryError::Validation(ValidationError::EmptyDefinition { sense_id })
                    if *sense_id == expected_id
            ),
            "{error:?}",
        );
    }

    #[test]
    fn validate_ids_accepts_unique_ids() {
        let yaml = include_str!("../tests/fixtures/valid-entries.yaml");
        let entries: Vec<Entry> = serde_saphyr::from_str(yaml).unwrap();

        validate_ids(&entries).unwrap();
    }

    #[test]
    fn validate_ids_rejects_duplicate_entry_ids() {
        let yaml = include_str!("../tests/fixtures/malformed-duplicate-entry-ids.yaml");
        let entries: Vec<Entry> = serde_saphyr::from_str(yaml).unwrap();
        let duplicate_id =
            EntryId(Uuid::parse_str("00000000-0000-4000-8000-000000000001").unwrap());

        assert_eq!(
            validate_ids(&entries),
            Err(ValidationError::DuplicateEntryId { id: duplicate_id }),
        );
    }

    #[test]
    fn validate_ids_rejects_duplicate_sense_ids_within_entry() {
        let yaml =
            include_str!("../tests/fixtures/malformed-duplicate-sense-ids-within-entry.yaml");
        let entries: Vec<Entry> = serde_saphyr::from_str(yaml).unwrap();
        let duplicate_id =
            SenseId(Uuid::parse_str("00000000-0000-4000-8000-000000000002").unwrap());

        assert_eq!(
            validate_ids(&entries),
            Err(ValidationError::DuplicateSenseId { id: duplicate_id }),
        );
    }

    #[test]
    fn validate_ids_rejects_duplicate_sense_ids_across_entries() {
        let yaml =
            include_str!("../tests/fixtures/malformed-duplicate-sense-ids-across-entries.yaml");
        let entries: Vec<Entry> = serde_saphyr::from_str(yaml).unwrap();
        let duplicate_id =
            SenseId(Uuid::parse_str("00000000-0000-4000-8000-000000000002").unwrap());

        assert_eq!(
            validate_ids(&entries),
            Err(ValidationError::DuplicateSenseId { id: duplicate_id }),
        );
    }
}
