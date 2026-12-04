use std::sync::Arc;

use miette::NamedSource;
use miette::SourceSpan;
use serde::Deserialize;
use serde_saphyr::Span;
use serde_saphyr::Spanned;

use super::ParseError;
use crate::Located;
use crate::located::Location;
use crate::located::Source;
use crate::unvalidated::UnvalidatedEntry;
use crate::unvalidated::UnvalidatedSchema;
use crate::unvalidated::UnvalidatedSense;

pub fn parse_yaml(input: NamedSource<String>) -> Result<UnvalidatedEntry, ParseError> {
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

    let data = entry.into_located(Arc::new(input));

    Ok(data)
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
    schema: Spanned<String>,
    id: Spanned<String>,
    term: Spanned<String>,
    pronunciation: Spanned<String>,
    senses: Spanned<Vec<YamlSense>>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct YamlSense {
    id: Spanned<String>,
    pos: Spanned<String>,
    definition: Spanned<String>,
    cue: Option<Spanned<String>>,
    examples: Spanned<Vec<Spanned<String>>>,
}

impl IntoLocated for YamlEntry {
    type Output = UnvalidatedEntry;

    fn into_located(self, source: Arc<Source>) -> Self::Output {
        UnvalidatedEntry {
            schema: self
                .schema
                .into_located(source.clone())
                .map(UnvalidatedSchema),
            id: self.id.into_located(source.clone()),
            term: self.term.into_located(source.clone()),
            pronunciation: self.pronunciation.into_located(source.clone()),
            senses: self
                .senses
                .into_located(source.clone())
                .map(|inner| inner.into_located(source.clone())),
        }
    }
}

impl IntoLocated for YamlSense {
    type Output = UnvalidatedSense;

    fn into_located(self, source: Arc<Source>) -> Self::Output {
        UnvalidatedSense {
            id: self.id.into_located(source.clone()),
            pos: self.pos.into_located(source.clone()),
            definition: self.definition.into_located(source.clone()),
            cue: self.cue.into_located(source.clone()),
            examples: self
                .examples
                .into_located(source.clone())
                .map(|inner| inner.into_located(source.clone())),
        }
    }
}

trait IntoLocated {
    type Output;

    fn into_located(self, source: Arc<Source>) -> Self::Output;
}

impl<T> IntoLocated for Spanned<T> {
    type Output = Located<T>;

    fn into_located(self, source: Arc<Source>) -> Self::Output {
        let value = self.value;
        let span = into_span(self.referenced.span());
        let location = Location { source, span };

        Located { value, location }
    }
}

impl<T: IntoLocated> IntoLocated for Option<T> {
    type Output = Option<T::Output>;

    fn into_located(self, source: Arc<Source>) -> Self::Output {
        self.map(|s| s.into_located(source))
    }
}

impl<T: IntoLocated> IntoLocated for Vec<T> {
    type Output = Vec<T::Output>;

    fn into_located(self, source: Arc<Source>) -> Self::Output {
        self.into_iter()
            .map(|spanned| spanned.into_located(source.clone()))
            .collect()
    }
}

fn into_span(span: Span) -> SourceSpan {
    span.byte_offset()
        .zip(span.byte_len())
        .and_then(|(offset, len)| {
            let offset = usize::try_from(offset).ok()?;
            let len = usize::try_from(len).ok()?;
            Some((offset, len).into())
        })
        .unwrap()
}

#[cfg(test)]
mod tests {
    use super::parse_yaml;
    use crate::test_support::UnvalidatedEntryValues;
    use crate::test_support::UnvalidatedSenseValues;
    use crate::test_support::fixture;

    #[test]
    fn parse_yaml_preserves_fields() {
        let actual =
            parse_yaml(fixture("valid-all-fields.yaml")).expect("Valid yaml must be accepted");

        let expected = UnvalidatedEntryValues {
            schema: "vocabulary/v1",
            id: "00000000-0000-4000-8000-000000000001",
            term: "light",
            pronunciation: "/laɪt/",
            senses: vec![
                UnvalidatedSenseValues {
                    id: "00000000-0000-4000-8000-000000000002",
                    pos: "noun",
                    definition: "Something that makes things visible.",
                    cue: Some("Illumination"),
                    examples: vec!["Turn on the {{light}}.", "The {{light}} is bright."],
                },
                UnvalidatedSenseValues {
                    id: "00000000-0000-4000-8000-000000000003",
                    pos: "adjective",
                    definition: "Not heavy.",
                    cue: None,
                    examples: vec!["This bag is {{light}}.", "Pack {{light}} clothes."],
                },
            ],
        };

        assert_eq!(actual.values(), expected);
    }

    #[test]
    fn parse_entry_rejects_malformed_yaml() {
        parse_yaml(fixture("malformed-yaml.yaml")).unwrap_err();
    }

    #[test]
    fn parse_entry_rejects_missing_pronunciation() {
        parse_yaml(fixture("malformed-missing-pronunciation.yaml")).unwrap_err();
    }

    #[test]
    fn parse_entry_rejects_unknown_field() {
        parse_yaml(fixture("malformed-unknown-field.yaml")).unwrap_err();
    }

    #[test]
    fn parse_entry_preserves_cue() {
        let document = parse_yaml(fixture("valid-cue.yaml")).unwrap();
        let cue = document.senses.value[0].cue.as_ref().unwrap();
        assert_eq!(cue.value, "electricity");
    }

    #[test]
    fn parse_entry_accepts_missing_cue() {
        let document = parse_yaml(fixture("valid-missing-cue.yaml")).unwrap();
        assert!(document.senses.value[0].cue.is_none());
    }

    #[test]
    fn parse_entry_accepts_null_cue() {
        let document = parse_yaml(fixture("valid-null-cue.yaml")).unwrap();
        assert!(document.senses.value[0].cue.is_none());
    }
}
