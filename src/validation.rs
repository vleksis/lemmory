use std::fmt;

use miette::SourceSpan;
use thiserror::Error;

use crate::highlighted_text::HighlightedText;
use crate::input::parsed::Located;
use crate::input::parsed::ParsedEntry;
use crate::input::parsed::ParsedSense;
use crate::vocabulary::Entry;
use crate::vocabulary::EntryId;
use crate::vocabulary::Sense;
use crate::vocabulary::SenseId;

#[derive(Debug, PartialEq, Eq)]
pub enum TextField {
    Term,
    Definition,
    Cue,
}

impl fmt::Display for TextField {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Term => "Term",
            Self::Definition => "Definition",
            Self::Cue => "Cue",
        })
    }
}

#[derive(Debug, PartialEq, Eq)]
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
    #[error("Entry must have at least 1 sense")]
    EmptySenses,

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

fn validate_text_field(field: TextField, value: &Located<String>) -> Option<ValidationDiagnostic> {
    let violation = validate_text(&value.value)?;

    Some(ValidationDiagnostic::new(
        ValidationError::InvalidText { field, violation },
        value.span,
    ))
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
        let mut errors = Vec::new();
        errors.extend(validate_text_field(TextField::Term, &entry.term));

        if entry.senses.value.is_empty() {
            errors.push(ValidationDiagnostic::new(
                ValidationError::EmptySenses,
                entry.senses.span,
            ));
        }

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
        let mut errors = Vec::new();
        errors.extend(validate_text_field(
            TextField::Definition,
            &sense.definition,
        ));

        if let Some(cue) = &sense.cue {
            errors.extend(validate_text_field(TextField::Cue, cue));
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diagnostic::MyError;
    use crate::test_support::parse_fixture;

    fn assert_validation_error(path: &str, expected: ValidationError) {
        let errors = parse_fixture(path).unwrap_err();

        let [MyError::Validation { error, .. }] = errors.as_slice() else {
            panic!("Expected exactly one validation error, got: {errors:?}");
        };

        assert_eq!(*error, expected);
    }

    #[test]
    fn parse_entry_rejects_empty_term() {
        assert_validation_error(
            "malformed-empty-term.yaml",
            ValidationError::InvalidText {
                field: TextField::Term,
                violation: TextViolation::Empty,
            },
        );
    }

    #[test]
    fn parse_entry_rejects_leading_term_whitespace() {
        assert_validation_error(
            "malformed-leading-term-whitespace.yaml",
            ValidationError::InvalidText {
                field: TextField::Term,
                violation: TextViolation::Untrimmed,
            },
        );
    }

    #[test]
    fn parse_entry_rejects_trailing_term_whitespace() {
        assert_validation_error(
            "malformed-trailing-term-whitespace.yaml",
            ValidationError::InvalidText {
                field: TextField::Term,
                violation: TextViolation::Untrimmed,
            },
        );
    }

    #[test]
    fn parse_entry_rejects_empty_senses() {
        assert_validation_error("malformed-empty-senses.yaml", ValidationError::EmptySenses);
    }

    #[test]
    fn parse_entry_rejects_empty_definition() {
        assert_validation_error(
            "malformed-empty-definition.yaml",
            ValidationError::InvalidText {
                field: TextField::Definition,
                violation: TextViolation::Empty,
            },
        );
    }

    #[test]
    fn parse_entry_rejects_leading_definition_whitespace() {
        assert_validation_error(
            "malformed-leading-definition-whitespace.yaml",
            ValidationError::InvalidText {
                field: TextField::Definition,
                violation: TextViolation::Untrimmed,
            },
        );
    }

    #[test]
    fn parse_entry_rejects_trailing_definition_whitespace() {
        assert_validation_error(
            "malformed-trailing-definition-whitespace.yaml",
            ValidationError::InvalidText {
                field: TextField::Definition,
                violation: TextViolation::Untrimmed,
            },
        );
    }

    #[test]
    fn parse_entry_rejects_empty_second_definition() {
        assert_validation_error(
            "malformed-empty-second-definition.yaml",
            ValidationError::InvalidText {
                field: TextField::Definition,
                violation: TextViolation::Empty,
            },
        );
    }

    #[test]
    fn parse_entry_rejects_empty_cue() {
        assert_validation_error(
            "malformed-empty-cue.yaml",
            ValidationError::InvalidText {
                field: TextField::Cue,
                violation: TextViolation::Empty,
            },
        );
    }

    #[test]
    fn parse_entry_rejects_whitespace_only_cue() {
        assert_validation_error(
            "malformed-whitespace-only-cue.yaml",
            ValidationError::InvalidText {
                field: TextField::Cue,
                violation: TextViolation::Empty,
            },
        );
    }

    #[test]
    fn parse_entry_rejects_leading_cue_whitespace() {
        assert_validation_error(
            "malformed-leading-cue-whitespace.yaml",
            ValidationError::InvalidText {
                field: TextField::Cue,
                violation: TextViolation::Untrimmed,
            },
        );
    }

    #[test]
    fn parse_entry_rejects_trailing_cue_whitespace() {
        assert_validation_error(
            "malformed-trailing-cue-whitespace.yaml",
            ValidationError::InvalidText {
                field: TextField::Cue,
                violation: TextViolation::Untrimmed,
            },
        );
    }
}
