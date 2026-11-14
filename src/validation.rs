use miette::SourceSpan;
use thiserror::Error;

use crate::highlighted_text::HighlightedText;
use crate::input::parsed::ParsedEntry;
use crate::input::parsed::ParsedSense;
use crate::vocabulary::Entry;
use crate::vocabulary::EntryId;
use crate::vocabulary::Sense;
use crate::vocabulary::SenseId;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ValidationError {
    #[error("Term should be trimmed")]
    UntrimmedTerm,
    #[error("Term cannot be empty")]
    EmptyTerm,
    #[error("Entry must have at least 1 sense")]
    EmptySenses,
    #[error("Definition should be trimmed")]
    UntrimmedDefinition,
    #[error("Definition cannot be empty")]
    EmptyDefinition,
    #[error("Cue should be trimmed")]
    UntrimmedCue,
    #[error("Cue cannot be empty")]
    EmptyCue,

    #[error("Text must contain at least one highlighted fragment")]
    MissingHighlight,
    #[error("Highlighted fragment cannot be empty")]
    EmptyHighlight,
    #[error("Highlight is missing its closing delimiter")]
    UnclosedHighlight,
    #[error("Highlights cannot be nested")]
    NestedHighlight,
    #[error("Closing highlight delimiter has no matching opening delimiter")]
    UnexpectedClose,

    #[error("Duplicate entry ID: {id}")]
    DuplicateEntryId { id: EntryId },
    #[error("Duplicate sense ID: {id}")]
    DuplicateSenseId { id: SenseId },
}

pub(crate) fn validate_entry(term: &str, sense_count: usize) -> Vec<ValidationError> {
    let mut errors = Vec::new();

    if term.trim() != term {
        errors.push(ValidationError::UntrimmedTerm);
    }

    if term.is_empty() {
        errors.push(ValidationError::EmptyTerm);
    }

    if sense_count == 0 {
        errors.push(ValidationError::EmptySenses);
    }

    errors
}

pub(crate) fn validate_definition(definition: &str) -> Vec<ValidationError> {
    let mut errors = Vec::new();

    if definition.trim() != definition {
        errors.push(ValidationError::UntrimmedDefinition);
    }

    if definition.is_empty() {
        errors.push(ValidationError::EmptyDefinition);
    }

    errors
}

pub(crate) fn validate_cue(cue: &str) -> Vec<ValidationError> {
    let mut errors = Vec::new();

    if cue.trim().is_empty() {
        errors.push(ValidationError::EmptyCue);
    } else if cue.trim() != cue {
        errors.push(ValidationError::UntrimmedCue);
    }

    errors
}

#[derive(Debug)]
pub(crate) struct ValidationDiagnostic {
    pub(crate) error: ValidationError,
    pub(crate) span: Option<SourceSpan>,
}

impl ValidationDiagnostic {
    fn new(error: ValidationError, span: Option<SourceSpan>) -> Self {
        Self { error, span }
    }
}

impl TryFrom<ParsedEntry> for Entry {
    type Error = Vec<ValidationDiagnostic>;

    fn try_from(entry: ParsedEntry) -> Result<Self, Self::Error> {
        let mut errors: Vec<_> = validate_entry(&entry.term.value, entry.senses.value.len())
            .into_iter()
            .map(|error| {
                let span = match &error {
                    ValidationError::EmptySenses => entry.senses.span,
                    _ => entry.term.span,
                };
                ValidationDiagnostic::new(error, span)
            })
            .collect();

        let mut senses = Vec::new();

        for parsed in entry.senses.value {
            match Sense::try_from(parsed) {
                Ok(sense) => senses.push(sense),
                Err(errs) => errors.extend(errs),
            }
        }

        if errors.is_empty() {
            Ok(Self::from_validated(
                entry.schema.value,
                entry.id.value,
                entry.term.value,
                entry.pronunciation.value,
                senses,
            ))
        } else {
            Err(errors)
        }
    }
}

impl TryFrom<ParsedSense> for Sense {
    type Error = Vec<ValidationDiagnostic>;

    fn try_from(sense: ParsedSense) -> Result<Self, Self::Error> {
        let mut errors: Vec<_> = validate_definition(&sense.definition.value)
            .into_iter()
            .map(|error| ValidationDiagnostic::new(error, sense.definition.span))
            .collect();

        if let Some(cue) = &sense.cue {
            errors.extend(
                validate_cue(&cue.value)
                    .into_iter()
                    .map(|error| ValidationDiagnostic::new(error, cue.span)),
            );
        }

        let mut examples = Vec::new();
        for example in sense.examples {
            match HighlightedText::parse(&example.value) {
                Ok(example) => examples.push(example),
                Err(error) => {
                    errors.push(ValidationDiagnostic::new(error, example.span));
                }
            }
        }

        let cue = sense.cue.map(|v| v.value);
        if errors.is_empty() {
            Ok(Self::from_validated(
                sense.id.value,
                sense.pos.value,
                sense.definition.value,
                cue,
                examples,
            ))
        } else {
            Err(errors)
        }
    }
}
