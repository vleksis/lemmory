use thiserror::Error;

use crate::vocabulary::EntryId;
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
