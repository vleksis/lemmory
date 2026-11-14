use miette::NamedSource;
use miette::SourceSpan;

use crate::diagnostic::MyError;
use crate::highlighted_text::HighlightedText;
use crate::validation::ValidationError;
use crate::validation::validate_cue;
use crate::validation::validate_definition;
use crate::validation::validate_entry;
use crate::vocabulary::Entry;
use crate::vocabulary::EntryId;
use crate::vocabulary::Pos;
use crate::vocabulary::Schema;
use crate::vocabulary::Sense;
use crate::vocabulary::SenseId;

#[derive(Debug)]
pub(crate) struct Located<T> {
    pub value: T,
    pub span: Option<SourceSpan>,
}

#[derive(Debug)]
pub(crate) struct ParsedEntry {
    pub schema: Located<Schema>,
    pub id: Located<EntryId>,
    pub term: Located<String>,
    pub pronunciation: Located<String>,
    pub senses: Located<Vec<ParsedSense>>,
}

#[derive(Debug)]
pub(crate) struct ParsedSense {
    pub id: Located<SenseId>,
    pub pos: Located<Pos>,
    pub definition: Located<String>,
    pub cue: Option<Located<String>>,
    pub examples: Vec<Located<String>>,
}

pub(crate) struct ParsedDocument {
    pub input: NamedSource<String>,
    pub data: ParsedEntry,
}

impl ParsedDocument {
    pub(crate) fn into_entry(self) -> Result<Entry, Vec<MyError>> {
        let mut errors: Vec<MyError> = Vec::new();

        let entry: Entry = match self.data.try_into() {
            Ok(entry) => entry,
            Err(e) => {
                errors.extend(e.into_iter().map(|e| MyError::Validation {
                    error: e.error,
                    span: e.span,
                    input: self.input.clone(),
                }));
                return Err(errors);
            }
        };

        Ok(entry)
    }
}

#[derive(Debug)]
pub(crate) struct ValidationDiagnostic {
    error: ValidationError,
    span: Option<SourceSpan>,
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
