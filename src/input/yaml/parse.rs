use std::sync::Arc;

use super::into_located::IntoLocated;
use super::word::YamlEntry;

use crate::ParseError;
use crate::source::Source;
use crate::source::SourceSpan;
use crate::unvalidated::UnvalidatedWord;

pub fn parse_yaml(input: Source) -> Result<UnvalidatedWord, ParseError> {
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
