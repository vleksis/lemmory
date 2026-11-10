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
    #[error("Definition for sense {sense_id} should be trimmed")]
    UntrimmedDefinition { sense_id: SenseId },
    #[error("Definition for sense {sense_id} cannot be empty")]
    EmptyDefinition { sense_id: SenseId },
    #[error("Cue for sense {sense_id} should be trimmed")]
    UntrimmedCue { sense_id: SenseId },
    #[error("Cue for sense {sense_id} cannot be empty")]
    EmptyCue { sense_id: SenseId },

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

pub(crate) fn validate_definition(sense_id: SenseId, definition: &str) -> Vec<ValidationError> {
    let mut errors = Vec::new();

    if definition.trim() != definition {
        errors.push(ValidationError::UntrimmedDefinition { sense_id });
    }

    if definition.is_empty() {
        errors.push(ValidationError::EmptyDefinition { sense_id });
    }

    errors
}

pub(crate) fn validate_cue(sense_id: SenseId, cue: &str) -> Vec<ValidationError> {
    let mut errors = Vec::new();

    if cue.trim().is_empty() {
        errors.push(ValidationError::EmptyCue { sense_id });
    } else if cue.trim() != cue {
        errors.push(ValidationError::UntrimmedCue { sense_id });
    }

    errors
}
