use miette::NamedSource;
use miette::SourceSpan;
use serde::Deserialize;
use serde_saphyr::Spanned;

use crate::diagnostic::MyError;
use crate::input::parsed::Located;
use crate::input::parsed::ParsedDocument;
use crate::input::parsed::ParsedEntry;
use crate::input::parsed::ParsedSense;
use crate::vocabulary::EntryId;
use crate::vocabulary::Pos;
use crate::vocabulary::Schema;
use crate::vocabulary::SenseId;

pub(crate) fn parse_yaml(input: NamedSource<String>) -> Result<ParsedDocument, MyError> {
    let options = serde_saphyr::options! { with_snippet: false };
    let entry: YamlEntry = match serde_saphyr::from_str_with_options(input.inner(), options) {
        Ok(entry) => entry,
        Err(e) => {
            return Err(MyError::Yaml {
                span: yaml_error_span(&e, input.inner()),
                source: e,
                input,
            });
        }
    };

    Ok(ParsedDocument {
        input,
        data: entry.into(),
    })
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
struct YamlEntry {
    schema: Spanned<Schema>,
    id: Spanned<EntryId>,
    term: Spanned<String>,
    pronunciation: Spanned<String>,
    senses: Spanned<Vec<YamlSense>>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct YamlSense {
    id: Spanned<SenseId>,
    pos: Spanned<Pos>,
    definition: Spanned<String>,
    cue: Option<Spanned<String>>,
    examples: Vec<Spanned<String>>,
}

impl<T> From<Spanned<T>> for Located<T> {
    fn from(value: Spanned<T>) -> Self {
        let span = value.referenced.span();
        let span = span
            .byte_offset()
            .zip(span.byte_len())
            .and_then(|(offset, len)| {
                let offset = usize::try_from(offset).ok()?;
                let len = usize::try_from(len).ok()?;
                Some((offset, len).into())
            });

        Self {
            value: value.value,
            span,
        }
    }
}

impl From<YamlEntry> for ParsedEntry {
    fn from(entry: YamlEntry) -> Self {
        let senses = Located::from(entry.senses);

        Self {
            schema: entry.schema.into(),
            id: entry.id.into(),
            term: entry.term.into(),
            pronunciation: entry.pronunciation.into(),
            senses: Located {
                value: senses.value.into_iter().map(ParsedSense::from).collect(),
                span: senses.span,
            },
        }
    }
}

impl From<YamlSense> for ParsedSense {
    fn from(sense: YamlSense) -> Self {
        Self {
            id: sense.id.into(),
            pos: sense.pos.into(),
            definition: sense.definition.into(),
            cue: sense.cue.map(Located::from),
            examples: sense.examples.into_iter().map(Located::from).collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::parse_fixture;
    use crate::validation::ValidationError;

    fn assert_yaml_error(path: &str) {
        let errors = parse_fixture(path).unwrap_err();

        assert!(
            matches!(errors.as_slice(), [MyError::Yaml { .. }]),
            "Expected exactly one YAML error, got: {errors:?}"
        );
    }

    fn assert_validation_error(path: &str, expected: ValidationError) {
        let errors = parse_fixture(path).unwrap_err();

        let [MyError::Validation { error, .. }] = errors.as_slice() else {
            panic!("Expected exactly one validation error, got: {errors:?}");
        };

        assert_eq!(*error, expected);
    }

    #[test]
    fn parse_entry_rejects_malformed_yaml() {
        assert_yaml_error("malformed-yaml.yaml");
    }

    #[test]
    fn parse_entry_rejects_invalid_entry_id() {
        assert_yaml_error("malformed-entry-id.yaml");
    }

    #[test]
    fn parse_entry_rejects_invalid_sense_id() {
        assert_yaml_error("malformed-sense-id.yaml");
    }

    #[test]
    fn parse_entry_rejects_missing_pronunciation() {
        assert_yaml_error("malformed-missing-pronunciation.yaml");
    }

    #[test]
    fn parse_entry_rejects_unknown_field() {
        assert_yaml_error("malformed-unknown-field.yaml");
    }

    #[test]
    fn parse_entry_rejects_empty_term() {
        assert_validation_error("malformed-empty-term.yaml", ValidationError::EmptyTerm);
    }

    #[test]
    fn parse_entry_rejects_leading_term_whitespace() {
        assert_validation_error(
            "malformed-leading-term-whitespace.yaml",
            ValidationError::UntrimmedTerm,
        );
    }

    #[test]
    fn parse_entry_rejects_trailing_term_whitespace() {
        assert_validation_error(
            "malformed-trailing-term-whitespace.yaml",
            ValidationError::UntrimmedTerm,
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
            ValidationError::EmptyDefinition,
        );
    }

    #[test]
    fn parse_entry_rejects_leading_definition_whitespace() {
        assert_validation_error(
            "malformed-leading-definition-whitespace.yaml",
            ValidationError::UntrimmedDefinition,
        );
    }

    #[test]
    fn parse_entry_rejects_trailing_definition_whitespace() {
        assert_validation_error(
            "malformed-trailing-definition-whitespace.yaml",
            ValidationError::UntrimmedDefinition,
        );
    }

    #[test]
    fn parse_entry_rejects_empty_second_definition() {
        assert_validation_error(
            "malformed-empty-second-definition.yaml",
            ValidationError::EmptyDefinition,
        );
    }

    #[test]
    fn parse_entry_preserves_cue() {
        let entry = parse_fixture("valid-cue.yaml").unwrap();

        assert_eq!(entry.sense_views().next().unwrap().cue, Some("electricity"));
    }

    #[test]
    fn parse_entry_accepts_missing_cue() {
        let entry = parse_fixture("valid-missing-cue.yaml").unwrap();

        assert_eq!(entry.sense_views().next().unwrap().cue, None);
    }

    #[test]
    fn parse_entry_accepts_null_cue() {
        let entry = parse_fixture("valid-null-cue.yaml").unwrap();

        assert_eq!(entry.sense_views().next().unwrap().cue, None);
    }

    #[test]
    fn parse_entry_rejects_empty_cue() {
        assert_validation_error("malformed-empty-cue.yaml", ValidationError::EmptyCue);
    }

    #[test]
    fn parse_entry_rejects_whitespace_only_cue() {
        assert_validation_error(
            "malformed-whitespace-only-cue.yaml",
            ValidationError::EmptyCue,
        );
    }

    #[test]
    fn parse_entry_rejects_leading_cue_whitespace() {
        assert_validation_error(
            "malformed-leading-cue-whitespace.yaml",
            ValidationError::UntrimmedCue,
        );
    }

    #[test]
    fn parse_entry_rejects_trailing_cue_whitespace() {
        assert_validation_error(
            "malformed-trailing-cue-whitespace.yaml",
            ValidationError::UntrimmedCue,
        );
    }
}
