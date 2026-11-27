use miette::NamedSource;
use miette::SourceSpan;
use serde::Deserialize;
use serde_saphyr::Spanned;

use super::ParseError;
use crate::unvalidated::Located;
use crate::unvalidated::ParsedDocument;
use crate::unvalidated::UnvalidatedEntry;
use crate::unvalidated::UnvalidatedSense;
use crate::vocabulary::EntryId;
use crate::vocabulary::Pos;
use crate::vocabulary::Schema;
use crate::vocabulary::SenseId;

pub fn parse_yaml(input: NamedSource<String>) -> Result<ParsedDocument, ParseError> {
    let options = serde_saphyr::options! { with_snippet: false };
    let entry: YamlEntry = match serde_saphyr::from_str_with_options(input.inner(), options) {
        Ok(entry) => entry,
        Err(e) => {
            return Err(ParseError {
                format: "YAML",
                span: yaml_error_span(&e, input.inner()),
                source: Box::new(e),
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
    examples: Spanned<Vec<Spanned<String>>>,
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

impl From<YamlEntry> for UnvalidatedEntry {
    fn from(entry: YamlEntry) -> Self {
        let senses = Located::from(entry.senses);

        Self {
            schema: entry.schema.into(),
            id: entry.id.into(),
            term: entry.term.into(),
            pronunciation: entry.pronunciation.into(),
            senses: Located {
                value: senses
                    .value
                    .into_iter()
                    .map(UnvalidatedSense::from)
                    .collect(),
                span: senses.span,
            },
        }
    }
}

impl From<YamlSense> for UnvalidatedSense {
    fn from(sense: YamlSense) -> Self {
        Self {
            id: sense.id.into(),
            pos: sense.pos.into(),
            definition: sense.definition.into(),
            cue: sense.cue.map(Located::from),
            examples: Located::from(sense.examples)
                .map(|items| items.into_iter().map(Located::from).collect()),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::test_support::parse_fixture;

    #[test]
    fn parse_entry_rejects_malformed_yaml() {
        parse_fixture("malformed-yaml.yaml").unwrap_err();
    }

    #[test]
    fn parse_entry_rejects_invalid_entry_id() {
        parse_fixture("malformed-entry-id.yaml").unwrap_err();
    }

    #[test]
    fn parse_entry_rejects_invalid_sense_id() {
        parse_fixture("malformed-sense-id.yaml").unwrap_err();
    }

    #[test]
    fn parse_entry_rejects_missing_pronunciation() {
        parse_fixture("malformed-missing-pronunciation.yaml").unwrap_err();
    }

    #[test]
    fn parse_entry_rejects_unknown_field() {
        parse_fixture("malformed-unknown-field.yaml").unwrap_err();
    }

    #[test]
    fn parse_entry_preserves_cue() {
        let document = parse_fixture("valid-cue.yaml").unwrap();
        let cue = document.data.senses.value[0].cue.as_ref().unwrap();
        assert_eq!(cue.value, "electricity");
    }

    #[test]
    fn parse_entry_accepts_missing_cue() {
        let document = parse_fixture("valid-missing-cue.yaml").unwrap();
        assert!(document.data.senses.value[0].cue.is_none());
    }

    #[test]
    fn parse_entry_accepts_null_cue() {
        let document = parse_fixture("valid-null-cue.yaml").unwrap();
        assert!(document.data.senses.value[0].cue.is_none());
    }
}
