use std::sync::Arc;

use serde::Deserialize;

use super::into_located::IntoLocated;
use super::note::Note;

use crate::ParseError;
use crate::source::Source;
use crate::source::SourceSpan;
use crate::unvalidated::UnvalidatedNote;

#[derive(Deserialize)]
struct NoteHeader {
    #[serde(rename = "type")]
    kind: NoteKind,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum NoteKind {
    Word,
    Expression,
}

pub fn parse_yaml(input: Source) -> Result<UnvalidatedNote, ParseError> {
    let note = match deserialize_note(input.inner()) {
        Ok(note) => note,
        Err(e) => {
            return Err(ParseError {
                format: "YAML",
                span: yaml_error_span(&e, input.inner()),
                source: Box::new(e),
                input,
            });
        }
    };

    Ok(note.into_located(Arc::new(input)))
}

fn deserialize_note(yaml: &str) -> Result<Note, serde_saphyr::Error> {
    let options = serde_saphyr::options! { with_snippet: false };
    let header: NoteHeader = serde_saphyr::from_str_with_options(yaml, options.clone())?;

    // Reading the selected struct directly from YAML preserves its field spans.
    match header.kind {
        NoteKind::Word => serde_saphyr::from_str_with_options(yaml, options).map(Note::Word),
        NoteKind::Expression => {
            serde_saphyr::from_str_with_options(yaml, options).map(Note::Expression)
        }
    }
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
