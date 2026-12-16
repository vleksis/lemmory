use std::collections::HashMap;
use std::fmt;
use std::iter;

use miette::Diagnostic;
use miette::LabeledSpan;
use miette::SourceCode;
use strum::VariantNames;
use thiserror::Error;
use uuid::Uuid;
use uuid::Variant;
use uuid::Version;

use crate::ExampleError;
use crate::Located;
use crate::Vocabulary;
use crate::example::ExampleText;
use crate::note::EntryId;
use crate::note::Pos;
use crate::note::Schema;
use crate::note::SenseId;
use crate::note::Word;
use crate::note::WordSense;
use crate::source::Location;
use crate::unvalidated::UnvalidatedEntry;
use crate::unvalidated::UnvalidatedSense;
use crate::unvalidated::UnvalidatedVocabulary;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum TextField {
    Schema,
    Term,
    Pronunciation,
    Pos,
    Definition,
    Cue,
    EntryId,
    SenseId,
    Example,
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
            Self::EntryId => "Entry ID",
            Self::SenseId => "Sense ID",
            Self::Example => "Example",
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
    #[error("Sense must have at least one example")]
    EmptyExamples,
    #[error("Part of speech must be one of [{}]", Pos::VARIANTS.join(", "))]
    InvalidPos,

    #[error(transparent)]
    InvalidExample(#[from] ExampleError),

    #[error("Not valid UUIDv4")]
    InvalidUuidV4,
    #[error("Use the lowercase, hyphenated UUID {expected}")]
    NonCanonicalUuid { expected: Uuid },

    #[error("Duplicate entry ID: {id}")]
    DuplicateEntryId { id: String },
    #[error("Duplicate sense ID: {id}")]
    DuplicateSenseId { id: String },
}

#[derive(Debug, Error, Diagnostic)]
#[error("{error}")]
#[diagnostic(forward(primary))]
pub struct ValidationDiagnostic {
    error: ValidationError,
    primary: DiagnosticLocation,
    #[related]
    related: Vec<DiagnosticLocation>,
}

impl ValidationDiagnostic {
    fn one(error: Located<ValidationError>) -> Self {
        Self {
            error: error.value,
            primary: DiagnosticLocation(error.location),
            related: Vec::new(),
        }
    }
}

#[derive(Debug, Error)]
#[error("Also occurs here")]
struct DiagnosticLocation(Location);

impl Diagnostic for DiagnosticLocation {
    fn source_code(&self) -> Option<&dyn SourceCode> {
        Some(self.0.source.as_ref())
    }

    fn labels(&self) -> Option<Box<dyn Iterator<Item = LabeledSpan> + '_>> {
        Some(Box::new(iter::once(LabeledSpan::underline(self.0.span))))
    }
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

fn check_text(field: TextField, value: &str) -> Result<(), ValidationError> {
    if let Some(violation) = validate_text(value) {
        return Err(ValidationError::InvalidText { field, violation });
    }
    Ok(())
}

pub(crate) trait UnvalidatedField {
    type Validated;

    fn validate(self) -> Result<Self::Validated, ValidationError>;
}

impl<T: UnvalidatedField> Located<T> {
    fn validate(self) -> Result<Located<T::Validated>, Errors> {
        self.try_map(T::validate).map_err(Errors::one)
    }
}

#[derive(Debug)]
struct UnvalidatedEntryId(String);

impl UnvalidatedField for UnvalidatedEntryId {
    type Validated = EntryId;

    fn validate(self) -> Result<Self::Validated, ValidationError> {
        check_text(TextField::EntryId, &self.0)?;
        validate_uuid(self.0)
    }
}

#[derive(Debug)]
struct UnvalidatedSenseId(String);

impl UnvalidatedField for UnvalidatedSenseId {
    type Validated = SenseId;

    fn validate(self) -> Result<Self::Validated, ValidationError> {
        check_text(TextField::SenseId, &self.0)?;
        validate_uuid(self.0)
    }
}

#[derive(Debug)]
struct UnvalidatedPos(String);

impl UnvalidatedField for UnvalidatedPos {
    type Validated = Pos;

    fn validate(self) -> Result<Self::Validated, ValidationError> {
        check_text(TextField::Pos, &self.0)?;
        self.0.parse().map_err(|_| ValidationError::InvalidPos)
    }
}

#[derive(Debug)]
struct UnvalidatedTerm(String);

impl UnvalidatedField for UnvalidatedTerm {
    type Validated = String;

    fn validate(self) -> Result<Self::Validated, ValidationError> {
        check_text(TextField::Term, &self.0)?;
        Ok(self.0)
    }
}

#[derive(Debug)]
struct UnvalidatedPronunciation(String);

impl UnvalidatedField for UnvalidatedPronunciation {
    type Validated = String;

    fn validate(self) -> Result<Self::Validated, ValidationError> {
        check_text(TextField::Pronunciation, &self.0)?;
        Ok(self.0)
    }
}

#[derive(Debug)]
struct UnvalidatedDefinition(String);

impl UnvalidatedField for UnvalidatedDefinition {
    type Validated = String;

    fn validate(self) -> Result<Self::Validated, ValidationError> {
        check_text(TextField::Definition, &self.0)?;
        Ok(self.0)
    }
}

#[derive(Debug)]
struct UnvalidatedCue(String);

impl UnvalidatedField for UnvalidatedCue {
    type Validated = String;

    fn validate(self) -> Result<Self::Validated, ValidationError> {
        check_text(TextField::Cue, &self.0)?;
        Ok(self.0)
    }
}

#[derive(Debug)]
struct UnvalidatedExample(String);

impl UnvalidatedField for UnvalidatedExample {
    type Validated = ExampleText;

    fn validate(self) -> Result<Self::Validated, ValidationError> {
        check_text(TextField::Example, &self.0)?;
        ExampleText::parse(&self.0).map_err(Into::into)
    }
}

#[derive(Debug)]
struct UnvalidatedSchema(String);

impl UnvalidatedField for UnvalidatedSchema {
    type Validated = Schema;

    fn validate(self) -> Result<Self::Validated, ValidationError> {
        check_text(TextField::Schema, &self.0)?;
        self.0
            .parse()
            .map_err(|_| ValidationError::UnsupportedSchema)
    }
}

fn validate_uuid<T: From<Uuid>>(raw: String) -> Result<T, ValidationError> {
    let id = Uuid::try_parse(&raw).map_err(|_| ValidationError::InvalidUuidV4)?;

    if id.get_version() != Some(Version::Random) || id.get_variant() != Variant::RFC4122 {
        return Err(ValidationError::InvalidUuidV4);
    }

    if raw != id.to_string() {
        return Err(ValidationError::NonCanonicalUuid { expected: id });
    }

    Ok(id.into())
}

fn validate_examples(
    raw: Located<Vec<Located<String>>>,
) -> Result<Vec<Located<ExampleText>>, Errors> {
    if raw.as_inner().is_empty() {
        return Err(Errors::one(raw.with_value(ValidationError::EmptyExamples)));
    }

    collect_all(
        raw.into_inner()
            .into_iter()
            .map(|e| e.map(UnvalidatedExample).validate()),
    )
}

fn validate_sense(raw: UnvalidatedSense, ids: &mut IdLocator) -> Result<WordSense, Errors> {
    let id = raw
        .id
        .map(UnvalidatedSenseId)
        .validate()
        .inspect(|id| ids.add_sense(id.clone()));
    let pos = raw.pos.map(UnvalidatedPos).validate();
    let definition = raw.definition.map(UnvalidatedDefinition).validate();
    let cue = raw
        .cue
        .map(|l| l.map(UnvalidatedCue).validate())
        .transpose();
    let examples = validate_examples(raw.examples);

    let (id, pos, definition, cue, examples) = collect!(id, pos, definition, cue, examples)?;

    Ok(WordSense::from_validated(
        id.into_inner(),
        pos.into_inner(),
        definition.into_inner(),
        cue.map(Located::into_inner),
        examples.into_iter().map(Located::into_inner).collect(),
    ))
}

fn validate_senses(
    raw: Located<Vec<UnvalidatedSense>>,
    ids: &mut IdLocator,
) -> Result<Vec<WordSense>, Errors> {
    if raw.as_inner().is_empty() {
        return Err(Errors::one(raw.with_value(ValidationError::EmptySenses)));
    }

    collect_all(raw.into_inner().into_iter().map(|s| validate_sense(s, ids)))
}

fn validate_entry(raw: UnvalidatedEntry, ids: &mut IdLocator) -> Result<Word, Errors> {
    let schema = raw.schema.map(UnvalidatedSchema).validate();
    let id = raw
        .id
        .map(UnvalidatedEntryId)
        .validate()
        .inspect(|id| ids.add_entry(id.clone()));
    let term = raw.term.map(UnvalidatedTerm).validate();
    let pronunciation = raw.pronunciation.map(UnvalidatedPronunciation).validate();
    let senses = validate_senses(raw.senses, ids);

    let (schema, id, term, pronunciation, senses) =
        collect!(schema, id, term, pronunciation, senses)?;

    Ok(Word::from_validated(
        schema.into_inner(),
        id.into_inner(),
        term.into_inner(),
        pronunciation.into_inner(),
        senses,
    ))
}

impl UnvalidatedVocabulary {
    pub fn validate(self) -> Result<Vocabulary, Vec<ValidationDiagnostic>> {
        let mut entries = Vec::new();
        let mut errors = Vec::new();
        let mut ids = IdLocator::new();

        for entry in self.entries {
            match validate_entry(entry, &mut ids) {
                Ok(entry) => entries.push(entry),
                Err(errs) => errors.extend(errs.0.into_iter().map(ValidationDiagnostic::one)),
            }
        }
        errors.extend(ids.check());

        if errors.is_empty() {
            Ok(Vocabulary::from_entries(entries))
        } else {
            Err(errors)
        }
    }
}

#[derive(Debug, Default)]
struct IdLocator {
    entries: HashMap<EntryId, Vec<Location>>,
    senses: HashMap<SenseId, Vec<Location>>,
}

impl IdLocator {
    fn new() -> Self {
        Self::default()
    }

    fn add_entry(&mut self, entry: Located<EntryId>) {
        let Located {
            value: id,
            location,
        } = entry;
        self.entries.entry(id).or_default().push(location);
    }

    fn add_sense(&mut self, entry: Located<SenseId>) {
        let Located {
            value: id,
            location,
        } = entry;
        self.senses.entry(id).or_default().push(location);
    }

    fn check(self) -> impl Iterator<Item = ValidationDiagnostic> {
        let entries = Self::duplicates(self.entries, |id| ValidationError::DuplicateEntryId {
            id: id.to_string(),
        });
        let senses = Self::duplicates(self.senses, |id| ValidationError::DuplicateSenseId {
            id: id.to_string(),
        });
        entries.chain(senses)
    }

    fn duplicates<T>(
        ids: HashMap<T, Vec<Location>>,
        error: impl Fn(T) -> ValidationError,
    ) -> impl Iterator<Item = ValidationDiagnostic> {
        ids.into_iter().filter_map(move |(id, locations)| {
            if locations.len() < 2 {
                return None;
            }
            let mut locations = locations.into_iter().map(DiagnosticLocation);
            Some(ValidationDiagnostic {
                error: error(id),
                primary: locations.next()?,
                related: locations.collect(),
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[track_caller]
    fn assert_error(errors: Vec<ValidationDiagnostic>, expected: ValidationError) {
        let errors: Vec<_> = errors
            .into_iter()
            .map(|diagnostic| diagnostic.error)
            .collect();
        assert_eq!(errors, [expected]);
    }

    #[test]
    fn validate_entry_rejects_unsupported_schema() {
        let errors = UnvalidatedEntry::valid_default()
            .with_schema("vocabulary/unsupported")
            .into_vocabulary()
            .validate()
            .expect_err("Unsupported schema version must be rejected");

        assert_error(errors, ValidationError::UnsupportedSchema);
    }

    #[test]
    fn validate_entry_rejects_empty_schema() {
        let errors = UnvalidatedEntry::valid_default()
            .with_schema("")
            .into_vocabulary()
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
            .into_vocabulary()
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
            .into_vocabulary()
            .validate()
            .expect_err("Non UUID entry id must be rejected");

        assert_error(errors, ValidationError::InvalidUuidV4);
    }

    #[test]
    fn validate_entry_rejects_entry_wrong_version_uuid() {
        let errors = UnvalidatedEntry::valid_default()
            .with_id("00000000-0000-7000-8000-000000000000")
            .into_vocabulary()
            .validate()
            .expect_err("Wrong version UUID entry id must be rejected");

        assert_error(errors, ValidationError::InvalidUuidV4);
    }

    #[test]
    fn validate_entry_rejects_uppercase_uuid() {
        let errors = UnvalidatedEntry::valid_default()
            .with_id("01234567-89AB-4CDE-8FAB-0123456789AB")
            .into_vocabulary()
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
            .into_vocabulary()
            .validate()
            .expect_err("Wrong variant UUID entry id must be rejected");

        assert_error(errors, ValidationError::InvalidUuidV4);
    }

    #[test]
    fn validate_entry_rejects_entry_nil_uuid() {
        let errors = UnvalidatedEntry::valid_default()
            .with_id("00000000-0000-0000-0000-000000000000")
            .into_vocabulary()
            .validate()
            .expect_err("Nil UUID entry id must be rejected");

        assert_error(errors, ValidationError::InvalidUuidV4);
    }

    #[test]
    fn validate_entry_rejects_malformed_sense_id() {
        let errors = UnvalidatedEntry::valid_default()
            .with_senses([UnvalidatedSense::valid_default().with_id("not-a-uuid")])
            .into_vocabulary()
            .validate()
            .expect_err("Non UUID sense id must be rejected");

        assert_error(errors, ValidationError::InvalidUuidV4);
    }

    #[test]
    fn validate_entry_rejects_wrong_sense_id_version() {
        let errors = UnvalidatedEntry::valid_default()
            .with_senses([
                UnvalidatedSense::valid_default().with_id("00000000-0000-7000-8000-000000000000")
            ])
            .into_vocabulary()
            .validate()
            .expect_err("Wrong version UUID sense id must be rejected");

        assert_error(errors, ValidationError::InvalidUuidV4);
    }

    #[test]
    fn validate_entry_rejects_uppercase_sense_id() {
        let errors = UnvalidatedEntry::valid_default()
            .with_senses([
                UnvalidatedSense::valid_default().with_id("01234567-89AB-4CDE-8FAB-0123456789AB")
            ])
            .into_vocabulary()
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
            .into_vocabulary()
            .validate()
            .expect_err("Wrong variant UUID sense id must be rejected");

        assert_error(errors, ValidationError::InvalidUuidV4);
    }

    #[test]
    fn validate_entry_rejects_nil_sense_id() {
        let errors = UnvalidatedEntry::valid_default()
            .with_senses([
                UnvalidatedSense::valid_default().with_id("00000000-0000-0000-0000-000000000000")
            ])
            .into_vocabulary()
            .validate()
            .expect_err("Nil UUID sense id must be rejected");

        assert_error(errors, ValidationError::InvalidUuidV4);
    }

    #[test]
    fn validate_entry_rejects_empty_term() {
        let errors = UnvalidatedEntry::valid_default()
            .with_term("")
            .into_vocabulary()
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
            .into_vocabulary()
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
            .into_vocabulary()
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
            .into_vocabulary()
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
            .into_vocabulary()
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
            .into_vocabulary()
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
            .into_vocabulary()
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
            .into_vocabulary()
            .validate()
            .expect_err("Empty senses must be rejected");

        assert_error(errors, ValidationError::EmptySenses);
    }

    #[test]
    fn validate_sense_accepts_verb() {
        let vocabulary = UnvalidatedEntry::valid_default()
            .with_senses([UnvalidatedSense::valid_default().with_pos("verb")])
            .into_vocabulary()
            .validate()
            .unwrap();

        assert_eq!(
            vocabulary.entries()[0].sense_views().next().unwrap().pos,
            Pos::Verb
        );
    }

    #[test]
    fn validate_sense_accepts_adverb() {
        let vocabulary = UnvalidatedEntry::valid_default()
            .with_senses([UnvalidatedSense::valid_default().with_pos("adverb")])
            .into_vocabulary()
            .validate()
            .unwrap();

        assert_eq!(
            vocabulary.entries()[0].sense_views().next().unwrap().pos,
            Pos::Adverb
        );
    }

    #[test]
    fn validate_entry_rejects_unknown_pos() {
        let errors = UnvalidatedEntry::valid_default()
            .with_senses([UnvalidatedSense::valid_default().with_pos("nonn")])
            .into_vocabulary()
            .validate()
            .expect_err("Unknown part of speech must be rejected");

        assert_error(errors, ValidationError::InvalidPos);
    }

    #[test]
    fn validate_entry_rejects_untrimmed_pos() {
        let errors = UnvalidatedEntry::valid_default()
            .with_senses([UnvalidatedSense::valid_default().with_pos("noun ")])
            .into_vocabulary()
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
            .into_vocabulary()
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
            .into_vocabulary()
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
            .into_vocabulary()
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
                UnvalidatedSense::valid_default()
                    .with_id("10000000-0000-4000-8000-000000000003")
                    .with_definition(""),
            ])
            .into_vocabulary()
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
            .into_vocabulary()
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
            .into_vocabulary()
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
            .into_vocabulary()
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
            .into_vocabulary()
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

    fn entry_with_ids(entry_id: &str, sense_id: &str) -> UnvalidatedEntry {
        UnvalidatedEntry::valid_default()
            .with_id(entry_id)
            .with_senses([UnvalidatedSense::valid_default().with_id(sense_id)])
    }

    #[test]
    fn validate_accepts_ids_unique_within_each_kind() {
        let first = "10000000-0000-4000-8000-000000000001";
        let second = "10000000-0000-4000-8000-000000000002";
        let entries = [entry_with_ids(first, second), entry_with_ids(second, first)];

        UnvalidatedVocabulary::from_entries(entries)
            .validate()
            .unwrap();
    }

    #[test]
    fn validate_rejects_duplicate_entry_ids() {
        let entry_id = "10000000-0000-4000-8000-000000000001";
        let entries = [
            entry_with_ids(entry_id, "10000000-0000-4000-8000-000000000002"),
            entry_with_ids(entry_id, "10000000-0000-4000-8000-000000000003"),
        ];

        let errors = UnvalidatedVocabulary::from_entries(entries)
            .validate()
            .unwrap_err();

        assert_error(
            errors,
            ValidationError::DuplicateEntryId {
                id: entry_id.into(),
            },
        );
    }

    #[test]
    fn validate_rejects_duplicate_sense_ids_within_entry() {
        let sense_id = "10000000-0000-4000-8000-000000000002";
        let entry = UnvalidatedEntry::valid_default().with_senses([
            UnvalidatedSense::valid_default().with_id(sense_id),
            UnvalidatedSense::valid_default().with_id(sense_id),
        ]);

        let errors = entry.into_vocabulary().validate().unwrap_err();

        assert_error(
            errors,
            ValidationError::DuplicateSenseId {
                id: sense_id.into(),
            },
        );
    }
}
