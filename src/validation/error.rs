use miette::Diagnostic;
use miette::LabeledSpan;
use miette::SourceCode;
use strum::VariantNames;
use thiserror::Error;
use uuid::Uuid;

use crate::ExampleError;
use crate::note::Pos;
use crate::note::Schema;
use crate::source::Located;
use crate::source::Location;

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

impl std::fmt::Display for TextField {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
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

impl std::fmt::Display for TextViolation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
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
    pub error: ValidationError,
    pub primary: DiagnosticLocation,
    #[related]
    pub related: Vec<DiagnosticLocation>,
}

impl ValidationDiagnostic {
    pub fn one(error: Located<ValidationError>) -> Self {
        Self {
            error: error.value,
            primary: DiagnosticLocation(error.location),
            related: Vec::new(),
        }
    }
}

#[derive(Debug, Error)]
#[error("Also occurs here")]
pub struct DiagnosticLocation(pub Location);

impl Diagnostic for DiagnosticLocation {
    fn source_code(&self) -> Option<&dyn SourceCode> {
        Some(self.0.source.as_ref())
    }

    fn labels(&self) -> Option<Box<dyn Iterator<Item = LabeledSpan> + '_>> {
        Some(Box::new(std::iter::once(LabeledSpan::underline(
            self.0.span,
        ))))
    }
}

#[derive(Debug)]
pub struct Errors(pub Vec<Located<ValidationError>>);

impl Errors {
    pub fn one(error: Located<ValidationError>) -> Self {
        Self(vec![error])
    }

    pub fn merge(&mut self, other: Self) {
        self.0.extend(other.0);
    }
}
