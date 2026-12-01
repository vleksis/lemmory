use std::collections::HashSet;
use std::fmt;

use miette::Diagnostic;
use miette::NamedSource;
use miette::SourceSpan;
use strum::VariantNames;
use thiserror::Error;
use uuid::Uuid;
use uuid::Variant;
use uuid::Version;

use crate::Located;
use crate::Pos;
use crate::Schema;
use crate::Vocabulary;
use crate::highlighted_text::HighlightedText;
use crate::highlighted_text::HighlightedTextError;
use crate::unvalidated::ParsedDocument;
use crate::unvalidated::UnvalidatedEntry;
use crate::unvalidated::UnvalidatedSense;
use crate::unvalidated::UnvalidatedVocabulary;
use crate::vocabulary::Entry;
use crate::vocabulary::Sense;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum TextField {
    Schema,
    Term,
    Pronunciation,
    Pos,
    Definition,
    Cue,
}

impl fmt::Display for TextField {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Schema => "Schema",
            Self::Term => "Term",
            Self::Pronunciation => "pronunciation",
            Self::Pos => "Part of speech",
            Self::Definition => "Definition",
            Self::Cue => "Cue",
        })
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum TextViolation {
    Empty,
    Untrimmed,
}

impl fmt::Display for TextViolation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Empty => "cannot be empty",
            Self::Untrimmed => "should be trimmed",
        })
    }
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ValidationError {
    #[error("{field} {violation}")]
    InvalidText {
        field: TextField,
        violation: TextViolation,
    },
    #[error("Unsupported schema. Expected {}", Schema::VARIANTS.join(" or "))]
    UnsupportedSchema,
    #[error("Entry must have at least 1 sense")]
    EmptySenses,
    #[error("Part of speech must be one of [{}]", Pos::VARIANTS.join(", "))]
    InvalidPos,

    #[error(transparent)]
    InvalidExample(#[from] HighlightedTextError),

    #[error("Not valid UUIDv4")]
    NotValidUuid,
    #[error("Use the lowercase, hyphenated UUID {expected}")]
    NonCanonicalUuid { expected: Uuid },

    #[error("Duplicate entry ID: {id}")]
    DuplicateEntryId { id: String },
    #[error("Duplicate sense ID: {id}")]
    DuplicateSenseId { id: String },
}

#[derive(Debug, Error, Diagnostic)]
#[error("{error}")]
#[diagnostic(forward(main))]
pub struct ValidationDiagnostic {
    error: ValidationError,
    main: SourceLocation,
    #[related]
    others: Vec<SourceLocation>,
}

#[derive(Debug, Error, Diagnostic)]
#[error("Also occurs in {}", input.name())]
struct SourceLocation {
    #[source_code]
    input: NamedSource<String>,
    #[label]
    span: Option<SourceSpan>,
}

#[derive(Debug)]
struct Errors(Vec<Located<ValidationError>>);

impl Errors {
    fn one(error: Located<ValidationError>) -> Self {
        Self(vec![error])
    }

    fn merge(&mut self, other: Self) {
        self.0.extend(other.0);
    }
}

fn zip_results<A, B>(a: Result<A, Errors>, b: Result<B, Errors>) -> Result<(A, B), Errors> {
    match (a, b) {
        (Ok(a), Ok(b)) => Ok((a, b)),
        (Err(mut a), Err(b)) => {
            a.merge(b);
            Err(a)
        }
        (Err(errors), _) | (_, Err(errors)) => Err(errors),
    }
}

fn collect_all<T>(results: impl IntoIterator<Item = Result<T, Errors>>) -> Result<Vec<T>, Errors> {
    let mut collected = Ok(Vec::new());
    for result in results {
        collected = zip_results(collected, result).map(|(mut items, item)| {
            items.push(item);
            items
        });
    }

    collected
}

macro_rules! collect {
    ($one:ident $(,)?) => {
        $one.map(|value| (value,))
    };
    ($first:ident, $($rest:ident),+ $(,)?) => {
        zip_results($first, collect!($($rest),+))
            .map(|($first, ($($rest,)+))| ($first, $($rest,)+))
    };
}

fn validate_text(value: &str) -> Option<TextViolation> {
    let trimmed = value.trim();

    if trimmed.is_empty() {
        return Some(TextViolation::Empty);
    }

    if trimmed != value {
        return Some(TextViolation::Untrimmed);
    }

    None
}

fn validate_text_field(field: TextField, value: Located<String>) -> Result<String, Errors> {
    let violation = validate_text(&value.value);

    match violation {
        Some(violation) => Err(Errors::one(Located {
            value: ValidationError::InvalidText { field, violation },
            span: value.span,
        })),
        None => Ok(value.into_inner()),
    }
}

fn validate_term(raw: Located<String>) -> Result<String, Errors> {
    validate_text_field(TextField::Term, raw)
}

fn validate_schema(raw: Located<String>) -> Result<Schema, Errors> {
    let span = raw.span;
    let value = validate_text_field(TextField::Schema, raw)?;
    value.parse().map_err(|_| {
        Errors::one(Located {
            value: ValidationError::UnsupportedSchema,
            span,
        })
    })
}

fn validate_id<T: From<Uuid>>(raw: Located<String>) -> Result<T, Errors> {
    let Located { value, span } = raw;
    let Ok(id) = Uuid::try_parse(&value) else {
        return Err(Errors::one(Located {
            value: ValidationError::NotValidUuid,
            span,
        }));
    };

    if !(id.get_version() == Some(Version::Random) && id.get_variant() == Variant::RFC4122) {
        return Err(Errors::one(Located {
            value: ValidationError::NotValidUuid,
            span,
        }));
    }

    if value != id.to_string() {
        return Err(Errors::one(Located {
            value: ValidationError::NonCanonicalUuid { expected: id },
            span,
        }));
    }

    Ok(id.into())
}

fn validate_pos(raw: Located<String>) -> Result<Pos, Errors> {
    let span = raw.span;
    let value = validate_text_field(TextField::Pos, raw)?;
    value.parse().map_err(|_| {
        Errors::one(Located {
            value: ValidationError::InvalidPos,
            span,
        })
    })
}

fn validate_pronunciation(raw: Located<String>) -> Result<String, Errors> {
    validate_text_field(TextField::Pronunciation, raw)
}

fn validate_definition(raw: Located<String>) -> Result<String, Errors> {
    validate_text_field(TextField::Definition, raw)
}

fn validate_cue(raw: Located<String>) -> Result<String, Errors> {
    validate_text_field(TextField::Cue, raw)
}

fn validate_example(raw: Located<String>) -> Result<HighlightedText, Errors> {
    HighlightedText::parse(raw.as_inner())
        .map_err(Into::into)
        .map_err(|error| Errors::one(raw.with_value(error)))
}

fn validate_examples(raw: Located<Vec<Located<String>>>) -> Result<Vec<HighlightedText>, Errors> {
    // TODO: add empty examples error

    collect_all(raw.into_inner().into_iter().map(validate_example))
}

fn validate_sense(raw: UnvalidatedSense) -> Result<Sense, Errors> {
    let id = validate_id(raw.id);
    let pos = validate_pos(raw.pos);
    let definition = validate_definition(raw.definition);
    let cue = raw.cue.map(validate_cue).transpose();
    let examples = validate_examples(raw.examples);

    let (id, pos, definition, cue, examples) = collect!(id, pos, definition, cue, examples)?;

    Ok(Sense::from_validated(id, pos, definition, cue, examples))
}

fn validate_senses(raw: Located<Vec<UnvalidatedSense>>) -> Result<Vec<Sense>, Errors> {
    if raw.as_inner().is_empty() {
        return Err(Errors::one(raw.with_value(ValidationError::EmptySenses)));
    }

    collect_all(raw.into_inner().into_iter().map(validate_sense))
}

fn validate_entry(raw: UnvalidatedEntry) -> Result<Entry, Errors> {
    let schema = validate_schema(raw.schema);
    let id = validate_id(raw.id);
    let term = validate_term(raw.term);
    let pronunciation = validate_pronunciation(raw.pronunciation);
    let senses = validate_senses(raw.senses);

    let (schema, id, term, pronunciation, senses) =
        collect!(schema, id, term, pronunciation, senses)?;

    Ok(Entry::from_validated(
        schema,
        id,
        term,
        pronunciation,
        senses,
    ))
}

impl UnvalidatedEntry {
    fn validate(self) -> Result<Entry, Vec<Located<ValidationError>>> {
        validate_entry(self).map_err(|e| e.0)
    }
}

pub(crate) fn validate_ids(documents: &[ParsedDocument]) -> Result<(), ValidationError> {
    let mut entry_ids = HashSet::new();
    let mut sense_ids = HashSet::new();

    for doc in documents {
        let entry = &doc.data;
        if !entry_ids.insert(entry.id.value.as_str()) {
            return Err(ValidationError::DuplicateEntryId {
                id: entry.id.as_inner().to_owned(),
            });
        }

        for sense in entry.senses.value.iter() {
            if !sense_ids.insert(sense.id.value.as_str()) {
                return Err(ValidationError::DuplicateSenseId {
                    id: sense.id.as_inner().to_owned(),
                });
            }
        }
    }

    Ok(())
}

impl UnvalidatedVocabulary {
    pub fn validate(self) -> Result<Vocabulary, Vec<ValidationDiagnostic>> {
        // TODO: integrate somehow
        let _ = validate_ids(&self.documents);

        let mut entries = Vec::new();
        let mut errors = Vec::new();

        for document in self.documents {
            match document.into_entry() {
                Ok(entry) => entries.push(entry),
                Err(errs) => errors.extend(errs),
            }
        }

        if errors.is_empty() {
            Ok(Vocabulary::from_entries(entries))
        } else {
            Err(errors)
        }
    }
}

impl ParsedDocument {
    pub(crate) fn into_entry(self) -> Result<Entry, Vec<ValidationDiagnostic>> {
        match self.data.validate() {
            Ok(entry) => Ok(entry),
            Err(errors) => {
                let errors = errors
                    .into_iter()
                    .map(|error| ValidationDiagnostic {
                        error: error.value,
                        main: SourceLocation {
                            input: self.input.clone(),
                            span: error.span,
                        },
                        others: vec![],
                    })
                    .collect();
                Err(errors)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::parse_documents;

    #[track_caller]
    fn assert_error(
        errors: impl IntoIterator<Item = Located<ValidationError>>,
        expected: ValidationError,
    ) {
        let errors: Vec<_> = errors.into_iter().map(Located::into_inner).collect();
        assert_eq!(errors, [expected]);
    }

    #[test]
    fn validate_entry_rejects_unsupported_schema() {
        let errors = UnvalidatedEntry::valid_default()
            .with_schema("vocabulary/unsupported")
            .validate()
            .expect_err("Unsupported schema version must be rejected");

        assert_error(errors, ValidationError::UnsupportedSchema);
    }

    #[test]
    fn validate_entry_rejects_empty_schema() {
        let errors = UnvalidatedEntry::valid_default()
            .with_schema("")
            .validate()
            .expect_err("Empty schema must be rejected");

        assert_error(
            errors,
            ValidationError::InvalidText {
                field: TextField::Schema,
                violation: TextViolation::Empty,
            },
        );
    }

    #[test]
    fn validate_entry_rejects_untrimmed_schema() {
        let errors = UnvalidatedEntry::valid_default()
            .with_schema("vocabulary/v1 ")
            .validate()
            .expect_err("Schema with trailing whitespace must be rejected");

        assert_error(
            errors,
            ValidationError::InvalidText {
                field: TextField::Schema,
                violation: TextViolation::Untrimmed,
            },
        );
    }

    #[test]
    fn validate_entry_rejects_entry_non_a_uuid() {
        let errors = UnvalidatedEntry::valid_default()
            .with_id("not-a-uuid")
            .validate()
            .expect_err("Non UUID entry id must be rejected");

        assert_error(errors, ValidationError::NotValidUuid);
    }

    #[test]
    fn validate_entry_rejects_entry_wrong_version_uuid() {
        let errors = UnvalidatedEntry::valid_default()
            .with_id("00000000-0000-7000-8000-000000000000")
            .validate()
            .expect_err("Wrong version UUID entry id must be rejected");

        assert_error(errors, ValidationError::NotValidUuid);
    }

    #[test]
    fn validate_entry_rejects_uppercase_uuid() {
        let errors = UnvalidatedEntry::valid_default()
            .with_id("01234567-89AB-4CDE-8FAB-0123456789AB")
            .validate()
            .expect_err("Uppercase UUID entry id must be rejected");

        assert_error(
            errors,
            ValidationError::NonCanonicalUuid {
                expected: uuid::uuid!("01234567-89ab-4cde-8fab-0123456789ab"),
            },
        );
    }

    #[test]
    fn validate_entry_rejects_entry_wrong_variant_uuid() {
        let errors = UnvalidatedEntry::valid_default()
            .with_id("00000000-0000-4000-0000-000000000000")
            .validate()
            .expect_err("Wrong variant UUID entry id must be rejected");

        assert_error(errors, ValidationError::NotValidUuid);
    }

    #[test]
    fn validate_entry_rejects_entry_nil_uuid() {
        let errors = UnvalidatedEntry::valid_default()
            .with_id("00000000-0000-0000-0000-000000000000")
            .validate()
            .expect_err("Nil UUID entry id must be rejected");

        assert_error(errors, ValidationError::NotValidUuid);
    }

    #[test]
    fn validate_entry_rejects_malformed_sense_id() {
        let errors = UnvalidatedEntry::valid_default()
            .with_senses([UnvalidatedSense::valid_default().with_id("not-a-uuid")])
            .validate()
            .expect_err("Non UUID sense id must be rejected");

        assert_error(errors, ValidationError::NotValidUuid);
    }

    #[test]
    fn validate_entry_rejects_wrong_sense_id_version() {
        let errors = UnvalidatedEntry::valid_default()
            .with_senses([
                UnvalidatedSense::valid_default().with_id("00000000-0000-7000-8000-000000000000")
            ])
            .validate()
            .expect_err("Wrong version UUID sense id must be rejected");

        assert_error(errors, ValidationError::NotValidUuid);
    }

    #[test]
    fn validate_entry_rejects_uppercase_sense_id() {
        let errors = UnvalidatedEntry::valid_default()
            .with_senses([
                UnvalidatedSense::valid_default().with_id("01234567-89AB-4CDE-8FAB-0123456789AB")
            ])
            .validate()
            .expect_err("Uppercase UUID sense id must be rejected");

        assert_error(
            errors,
            ValidationError::NonCanonicalUuid {
                expected: uuid::uuid!("01234567-89ab-4cde-8fab-0123456789ab"),
            },
        );
    }

    #[test]
    fn validate_entry_rejects_wrong_sense_id_variant() {
        let errors = UnvalidatedEntry::valid_default()
            .with_senses([
                UnvalidatedSense::valid_default().with_id("00000000-0000-4000-0000-000000000000")
            ])
            .validate()
            .expect_err("Wrong variant UUID sense id must be rejected");

        assert_error(errors, ValidationError::NotValidUuid);
    }

    #[test]
    fn validate_entry_rejects_nil_sense_id() {
        let errors = UnvalidatedEntry::valid_default()
            .with_senses([
                UnvalidatedSense::valid_default().with_id("00000000-0000-0000-0000-000000000000")
            ])
            .validate()
            .expect_err("Nil UUID sense id must be rejected");

        assert_error(errors, ValidationError::NotValidUuid);
    }

    #[test]
    fn validate_entry_rejects_empty_term() {
        let errors = UnvalidatedEntry::valid_default()
            .with_term("")
            .validate()
            .expect_err("Empty term must be rejected");

        assert_error(
            errors,
            ValidationError::InvalidText {
                field: TextField::Term,
                violation: TextViolation::Empty,
            },
        );
    }

    #[test]
    fn validate_entry_rejects_leading_term_whitespace() {
        let errors = UnvalidatedEntry::valid_default()
            .with_term(" light")
            .validate()
            .expect_err("Leading term whitespace must be rejected");

        assert_error(
            errors,
            ValidationError::InvalidText {
                field: TextField::Term,
                violation: TextViolation::Untrimmed,
            },
        );
    }

    #[test]
    fn validate_entry_rejects_trailing_term_whitespace() {
        let errors = UnvalidatedEntry::valid_default()
            .with_term(" light")
            .validate()
            .expect_err("Trailing term whitespace must be rejected");

        assert_error(
            errors,
            ValidationError::InvalidText {
                field: TextField::Term,
                violation: TextViolation::Untrimmed,
            },
        );
    }

    #[test]
    fn validate_entry_rejects_empty_pronunciation() {
        let errors = UnvalidatedEntry::valid_default()
            .with_pronunciation("")
            .validate()
            .expect_err("Empty pronunciation must be rejected");

        assert_error(
            errors,
            ValidationError::InvalidText {
                field: TextField::Pronunciation,
                violation: TextViolation::Empty,
            },
        );
    }

    #[test]
    fn validate_entry_rejects_whitespace_only_pronunciation() {
        let errors = UnvalidatedEntry::valid_default()
            .with_pronunciation(" \t")
            .validate()
            .expect_err("Whitespace only pronunciation must be rejected");

        assert_error(
            errors,
            ValidationError::InvalidText {
                field: TextField::Pronunciation,
                violation: TextViolation::Empty,
            },
        );
    }

    #[test]
    fn validate_entry_rejects_leading_pronunciation_whitespace() {
        let errors = UnvalidatedEntry::valid_default()
            .with_pronunciation(" /laɪt/")
            .validate()
            .expect_err("Leading pronunciation whitespace must be rejected");

        assert_error(
            errors,
            ValidationError::InvalidText {
                field: TextField::Pronunciation,
                violation: TextViolation::Untrimmed,
            },
        );
    }

    #[test]
    fn validate_entry_rejects_trailing_pronunciation_whitespace() {
        let errors = UnvalidatedEntry::valid_default()
            .with_pronunciation("/laɪt/ ")
            .validate()
            .expect_err("Trailing pronunciation whitespace must be rejected");

        assert_error(
            errors,
            ValidationError::InvalidText {
                field: TextField::Pronunciation,
                violation: TextViolation::Untrimmed,
            },
        );
    }

    #[test]
    fn validate_entry_rejects_empty_senses() {
        let errors = UnvalidatedEntry::valid_default()
            .with_senses([])
            .validate()
            .expect_err("Empty senses must be rejected");

        assert_error(errors, ValidationError::EmptySenses);
    }

    #[test]
    fn validate_sense_accepts_verb() {
        let entry = UnvalidatedEntry::valid_default()
            .with_senses([UnvalidatedSense::valid_default().with_pos("verb")])
            .validate()
            .unwrap();

        assert_eq!(entry.sense_views().next().unwrap().pos, Pos::Verb);
    }

    #[test]
    fn validate_sense_accepts_adverb() {
        let entry = UnvalidatedEntry::valid_default()
            .with_senses([UnvalidatedSense::valid_default().with_pos("adverb")])
            .validate()
            .unwrap();

        assert_eq!(entry.sense_views().next().unwrap().pos, Pos::Adverb);
    }

    #[test]
    fn validate_entry_rejects_unknown_pos() {
        let errors = UnvalidatedEntry::valid_default()
            .with_senses([UnvalidatedSense::valid_default().with_pos("nonn")])
            .validate()
            .expect_err("Unknown part of speech must be rejected");

        assert_error(errors, ValidationError::InvalidPos);
    }

    #[test]
    fn validate_entry_rejects_untrimmed_pos() {
        let errors = UnvalidatedEntry::valid_default()
            .with_senses([UnvalidatedSense::valid_default().with_pos("noun ")])
            .validate()
            .expect_err("Part of speech with trailing whitespace must be rejected");

        assert_error(
            errors,
            ValidationError::InvalidText {
                field: TextField::Pos,
                violation: TextViolation::Untrimmed,
            },
        );
    }

    #[test]
    fn validate_entry_rejects_empty_definition() {
        let errors = UnvalidatedEntry::valid_default()
            .with_senses([UnvalidatedSense::valid_default().with_definition("")])
            .validate()
            .expect_err("Empty definition must be rejected");

        assert_error(
            errors,
            ValidationError::InvalidText {
                field: TextField::Definition,
                violation: TextViolation::Empty,
            },
        );
    }

    #[test]
    fn validate_entry_rejects_leading_definition_whitespace() {
        let errors = UnvalidatedEntry::valid_default()
            .with_senses([UnvalidatedSense::valid_default().with_definition(" definition")])
            .validate()
            .expect_err("Leading whitespace definition must be rejected");

        assert_error(
            errors,
            ValidationError::InvalidText {
                field: TextField::Definition,
                violation: TextViolation::Untrimmed,
            },
        );
    }

    #[test]
    fn validate_entry_rejects_trailing_definition_whitespace() {
        let errors = UnvalidatedEntry::valid_default()
            .with_senses([UnvalidatedSense::valid_default().with_definition("definition ")])
            .validate()
            .expect_err("Trailing whitespace definition must be rejected");

        assert_error(
            errors,
            ValidationError::InvalidText {
                field: TextField::Definition,
                violation: TextViolation::Untrimmed,
            },
        );
    }

    #[test]
    fn validate_entry_rejects_empty_second_definition() {
        let errors = UnvalidatedEntry::valid_default()
            .with_senses([
                UnvalidatedSense::valid_default(),
                UnvalidatedSense::valid_default().with_definition(""),
            ])
            .validate()
            .expect_err("Empty definition must be rejected");

        assert_error(
            errors,
            ValidationError::InvalidText {
                field: TextField::Definition,
                violation: TextViolation::Empty,
            },
        );
    }

    #[test]
    fn validate_entry_rejects_empty_cue() {
        let errors = UnvalidatedEntry::valid_default()
            .with_senses([UnvalidatedSense::valid_default().with_cue(Some(""))])
            .validate()
            .expect_err("Empty present cue must be rejected");

        assert_error(
            errors,
            ValidationError::InvalidText {
                field: TextField::Cue,
                violation: TextViolation::Empty,
            },
        );
    }

    #[test]
    fn validate_entry_rejects_whitespace_only_cue() {
        let errors = UnvalidatedEntry::valid_default()
            .with_senses([UnvalidatedSense::valid_default().with_cue(Some(" "))])
            .validate()
            .expect_err("Whitespace only cue must be rejected");

        assert_error(
            errors,
            ValidationError::InvalidText {
                field: TextField::Cue,
                violation: TextViolation::Empty,
            },
        );
    }

    #[test]
    fn validate_entry_rejects_leading_cue_whitespace() {
        let errors = UnvalidatedEntry::valid_default()
            .with_senses([UnvalidatedSense::valid_default().with_cue(Some(" cue"))])
            .validate()
            .expect_err("Leading whitespace cue must be rejected");

        assert_error(
            errors,
            ValidationError::InvalidText {
                field: TextField::Cue,
                violation: TextViolation::Untrimmed,
            },
        );
    }

    #[test]
    fn validate_entry_rejects_trailing_cue_whitespace() {
        let errors = UnvalidatedEntry::valid_default()
            .with_senses([UnvalidatedSense::valid_default().with_cue(Some("cue "))])
            .validate()
            .expect_err("Trailing whitespace cue must be rejected");

        assert_error(
            errors,
            ValidationError::InvalidText {
                field: TextField::Cue,
                violation: TextViolation::Untrimmed,
            },
        );
    }

    #[test]
    fn validate_ids_accepts_unique_ids() {
        let documents = parse_documents(&["valid-entries"]);
        assert!(
            documents.len() >= 2,
            "Unique ids should be checked with multiple files"
        );
        validate_ids(&documents).unwrap();
    }

    #[test]
    fn validate_ids_rejects_duplicate_entry_ids() {
        let documents = parse_documents(&["malformed-duplicate-entry-ids"]);
        let duplicate_id = documents[0].data.id.value.clone();

        assert_eq!(
            validate_ids(&documents),
            Err(ValidationError::DuplicateEntryId { id: duplicate_id }),
        );
    }

    #[test]
    fn validate_ids_rejects_duplicate_sense_ids_within_entry() {
        let documents = parse_documents(&["malformed-duplicate-sense-ids-within-entry.yaml"]);
        let duplicate_id = documents[0].data.senses.value[0].id.as_inner().clone();

        assert_eq!(
            validate_ids(&documents),
            Err(ValidationError::DuplicateSenseId { id: duplicate_id }),
        );
    }

    #[test]
    fn validate_ids_rejects_duplicate_sense_ids_across_entries() {
        let documents = parse_documents(&["malformed-duplicate-sense-ids-across-entries"]);
        let duplicate_id = documents[0].data.senses.value[0].id.as_inner().clone();

        assert_eq!(
            validate_ids(&documents),
            Err(ValidationError::DuplicateSenseId { id: duplicate_id }),
        );
    }
}
