use miette::NamedSource;
use miette::SourceSpan;
use serde::Deserialize;
use serde_saphyr::Location;
use serde_saphyr::Spanned;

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

pub(crate) fn read_entry(input: NamedSource<String>) -> Result<Entry, Vec<MyError>> {
    let mut errors: Vec<MyError> = Vec::new();

    let options = serde_saphyr::options! { with_snippet: false };
    let entry: ParsedEntry = match serde_saphyr::from_str_with_options(input.inner(), options) {
        Ok(entry) => entry,
        Err(e) => {
            errors.push(MyError::Yaml {
                span: yaml_error_span(&e, input.inner()),
                source: e,
                input,
            });
            return Err(errors);
        }
    };

    let entry: Entry = match entry.try_into() {
        Ok(entry) => entry,
        Err(e) => {
            errors.extend(e.into_iter().map(|e| MyError::Validation {
                error: e.error,
                span: e.span,
                input: input.clone(),
            }));
            return Err(errors);
        }
    };

    Ok(entry)
}

fn yaml_error_span(error: &serde_saphyr::Error, input: &str) -> Option<SourceSpan> {
    let span = error.location()?.span();
    if span == serde_saphyr::Span::UNKNOWN {
        return None;
    }
    if let Some((offset, len)) = span.byte_offset().zip(span.byte_len()) {
        return Some((usize::try_from(offset).ok()?, usize::try_from(len).ok()?).into());
    }

    // Scanner errors use character offsets; miette expects byte offsets.
    let offset = usize::try_from(span.offset()).ok()?;
    let len = usize::try_from(span.len()).ok()?;
    let start = input
        .char_indices()
        .nth(offset)
        .map_or(input.len(), |(offset, _)| offset);
    let len = input[start..]
        .chars()
        .take(len)
        .map(char::len_utf8)
        .sum::<usize>();

    Some((start, len).into())
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ParsedEntry {
    schema: Spanned<Schema>,
    id: Spanned<EntryId>,
    term: Spanned<String>,
    pronunciation: Spanned<String>,
    senses: Spanned<Vec<ParsedSense>>,
}

#[derive(Debug, Deserialize)]
struct ParsedSense {
    id: Spanned<SenseId>,
    pos: Spanned<Pos>,
    definition: Spanned<String>,
    cue: Option<Spanned<String>>,
    examples: Vec<Spanned<String>>,
}

#[derive(Debug)]
pub(crate) struct ValidationDiagnostic {
    error: ValidationError,
    span: Option<SourceSpan>,
}

impl ValidationDiagnostic {
    fn new(error: ValidationError, location: Location) -> Self {
        let span = location.span();
        let span = span
            .byte_offset()
            .zip(span.byte_len())
            .and_then(|(offset, len)| {
                let offset = usize::try_from(offset).ok()?;
                let len = usize::try_from(len).ok()?;
                Some((offset, len).into())
            });

        Self { error, span }
    }
}

impl TryFrom<ParsedEntry> for Entry {
    type Error = Vec<ValidationDiagnostic>;

    fn try_from(entry: ParsedEntry) -> Result<Self, Self::Error> {
        let mut errors: Vec<_> = validate_entry(&entry.term.value, entry.senses.value.len())
            .into_iter()
            .map(|error| {
                let location = match &error {
                    ValidationError::EmptySenses => entry.senses.referenced,
                    _ => entry.term.referenced,
                };
                ValidationDiagnostic::new(error, location)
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
        let mut errors: Vec<_> = validate_definition(sense.id.value, &sense.definition.value)
            .into_iter()
            .map(|error| ValidationDiagnostic::new(error, sense.definition.referenced))
            .collect();

        if let Some(cue) = &sense.cue {
            errors.extend(
                validate_cue(sense.id.value, &cue.value)
                    .into_iter()
                    .map(|error| ValidationDiagnostic::new(error, cue.referenced)),
            );
        }

        let mut examples = Vec::new();
        for example in sense.examples {
            match HighlightedText::parse(&example.value) {
                Ok(example) => examples.push(example),
                Err(error) => {
                    errors.push(ValidationDiagnostic::new(error, example.referenced));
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
    use crate::test_support::fixture;

    fn assert_yaml_error(input: NamedSource<String>) {
        let errors = read_entry(input).unwrap_err();

        assert!(
            matches!(errors.as_slice(), [MyError::Yaml { .. }]),
            "Expected exactly one YAML error, got: {errors:?}"
        );
    }

    fn assert_validation_error(input: NamedSource<String>, expected: ValidationError) {
        let errors = read_entry(input).unwrap_err();

        let [MyError::Validation { error, .. }] = errors.as_slice() else {
            panic!("Expected exactly one validation error, got: {errors:?}");
        };

        assert_eq!(*error, expected);
    }

    #[test]
    fn parse_entry_rejects_malformed_yaml() {
        assert_yaml_error(fixture!("malformed-yaml.yaml"));
    }

    #[test]
    fn parse_entry_rejects_invalid_entry_id() {
        assert_yaml_error(fixture!("malformed-entry-id.yaml"));
    }

    #[test]
    fn parse_entry_rejects_invalid_sense_id() {
        assert_yaml_error(fixture!("malformed-sense-id.yaml"));
    }

    #[test]
    fn parse_entry_rejects_missing_pronunciation() {
        assert_yaml_error(fixture!("malformed-missing-pronunciation.yaml"));
    }

    #[test]
    fn parse_entry_rejects_unknown_field() {
        assert_yaml_error(fixture!("malformed-unknown-field.yaml"));
    }

    #[test]
    fn parse_entry_rejects_empty_term() {
        assert_validation_error(
            fixture!("malformed-empty-term.yaml"),
            ValidationError::EmptyTerm,
        );
    }

    #[test]
    fn parse_entry_rejects_leading_term_whitespace() {
        assert_validation_error(
            fixture!("malformed-leading-term-whitespace.yaml"),
            ValidationError::UntrimmedTerm,
        );
    }

    #[test]
    fn parse_entry_rejects_trailing_term_whitespace() {
        assert_validation_error(
            fixture!("malformed-trailing-term-whitespace.yaml"),
            ValidationError::UntrimmedTerm,
        );
    }

    #[test]
    fn parse_entry_rejects_empty_senses() {
        assert_validation_error(
            fixture!("malformed-empty-senses.yaml"),
            ValidationError::EmptySenses,
        );
    }

    #[test]
    fn parse_entry_rejects_empty_definition() {
        assert_validation_error(
            fixture!("malformed-empty-definition.yaml"),
            ValidationError::EmptyDefinition {
                sense_id: serde_saphyr::from_str("00000000-0000-4000-8000-000000000002").unwrap(),
            },
        );
    }

    #[test]
    fn parse_entry_rejects_leading_definition_whitespace() {
        assert_validation_error(
            fixture!("malformed-leading-definition-whitespace.yaml"),
            ValidationError::UntrimmedDefinition {
                sense_id: serde_saphyr::from_str("00000000-0000-4000-8000-000000000002").unwrap(),
            },
        );
    }

    #[test]
    fn parse_entry_rejects_trailing_definition_whitespace() {
        assert_validation_error(
            fixture!("malformed-trailing-definition-whitespace.yaml"),
            ValidationError::UntrimmedDefinition {
                sense_id: serde_saphyr::from_str("00000000-0000-4000-8000-000000000002").unwrap(),
            },
        );
    }

    #[test]
    fn parse_entry_rejects_empty_second_definition() {
        assert_validation_error(
            fixture!("malformed-empty-second-definition.yaml"),
            ValidationError::EmptyDefinition {
                sense_id: serde_saphyr::from_str("00000000-0000-4000-8000-000000000003").unwrap(),
            },
        );
    }

    #[test]
    fn parse_entry_preserves_cue() {
        let entry = read_entry(fixture!("valid-cue.yaml")).unwrap();

        assert_eq!(entry.sense_views().next().unwrap().cue, Some("electricity"));
    }

    #[test]
    fn parse_entry_accepts_missing_cue() {
        let entry = read_entry(fixture!("valid-missing-cue.yaml")).unwrap();

        assert_eq!(entry.sense_views().next().unwrap().cue, None);
    }

    #[test]
    fn parse_entry_accepts_null_cue() {
        let entry = read_entry(fixture!("valid-null-cue.yaml")).unwrap();

        assert_eq!(entry.sense_views().next().unwrap().cue, None);
    }

    #[test]
    fn parse_entry_rejects_empty_cue() {
        assert_validation_error(
            fixture!("malformed-empty-cue.yaml"),
            ValidationError::EmptyCue {
                sense_id: serde_saphyr::from_str("00000000-0000-4000-8000-000000000002").unwrap(),
            },
        );
    }

    #[test]
    fn parse_entry_rejects_whitespace_only_cue() {
        assert_validation_error(
            fixture!("malformed-whitespace-only-cue.yaml"),
            ValidationError::EmptyCue {
                sense_id: serde_saphyr::from_str("00000000-0000-4000-8000-000000000002").unwrap(),
            },
        );
    }

    #[test]
    fn parse_entry_rejects_leading_cue_whitespace() {
        assert_validation_error(
            fixture!("malformed-leading-cue-whitespace.yaml"),
            ValidationError::UntrimmedCue {
                sense_id: serde_saphyr::from_str("00000000-0000-4000-8000-000000000002").unwrap(),
            },
        );
    }

    #[test]
    fn parse_entry_rejects_trailing_cue_whitespace() {
        assert_validation_error(
            fixture!("malformed-trailing-cue-whitespace.yaml"),
            ValidationError::UntrimmedCue {
                sense_id: serde_saphyr::from_str("00000000-0000-4000-8000-000000000002").unwrap(),
            },
        );
    }
}
