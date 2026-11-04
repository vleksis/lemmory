#![allow(clippy::result_large_err)] // TODO: Reduce error size

use std::collections::HashSet;
use std::fmt;
use std::fmt::Write;
use std::fs;
use std::io;
use std::path::Path;
use std::path::PathBuf;

use miette::Diagnostic;
use miette::NamedSource;
use miette::SourceSpan;
use minijinja::Environment;
use minijinja::context;
use minijinja::value::Serde;
use serde::Deserialize;
use serde::Serialize;
use serde_saphyr::Location;
use serde_saphyr::Spanned;
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Error, Diagnostic)]
#[error("Found {} errors", .errors.len())]
pub struct ErrCollection {
    #[related]
    errors: Vec<MyError>,
}

fn load(path: &Path) -> Result<NamedSource<String>, MyError> {
    let source = match fs::read_to_string(path) {
        Ok(source) => source,
        Err(e) => {
            return Err(MyError::Io {
                path: path.to_owned(),
                source: e,
            });
        }
    };

    Ok(NamedSource::new(path.display().to_string(), source))
}

pub fn get_collection(paths: &[PathBuf]) -> Result<Vocabulary, ErrCollection> {
    let mut errors = Vec::new();
    let mut entries = Vec::new();

    for path in paths {
        match get_entry(path) {
            Ok(entry) => entries.push(entry),
            Err(errs) => errors.extend(errs),
        }
    }

    if errors.is_empty() {
        Ok(Vocabulary { entries })
    } else {
        Err(ErrCollection { errors })
    }
}

fn read_entry(input: NamedSource<String>) -> Result<Entry, Vec<MyError>> {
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

fn get_entry(path: &Path) -> Result<Entry, Vec<MyError>> {
    let input = match load(path) {
        Ok(input) => input,
        Err(e) => {
            return Err(vec![e]);
        }
    };

    read_entry(input)
}

#[derive(Debug, Error, Diagnostic)]
pub enum MyError {
    #[error("Failed to read {}", path.display())]
    Io {
        #[source]
        source: io::Error,
        path: PathBuf,
    },

    #[error("Invalid YAML in {}", input.name())]
    Yaml {
        #[source]
        source: serde_saphyr::Error,
        #[label]
        span: Option<SourceSpan>,
        #[source_code]
        input: NamedSource<String>,
    },

    #[error("{error}")]
    Validation {
        error: ValidationError,
        #[label]
        span: Option<SourceSpan>,
        #[source_code]
        input: NamedSource<String>,
    },
}

#[derive(Debug)]
pub struct Vocabulary {
    entries: Vec<Entry>,
}

impl IntoIterator for Vocabulary {
    type Item = Entry;
    type IntoIter = std::vec::IntoIter<Entry>;

    fn into_iter(self) -> Self::IntoIter {
        self.entries.into_iter()
    }
}

impl<'a> IntoIterator for &'a Vocabulary {
    type Item = &'a Entry;
    type IntoIter = std::slice::Iter<'a, Entry>;

    fn into_iter(self) -> Self::IntoIter {
        self.entries.iter()
    }
}

#[derive(Debug, Serialize)]
pub struct Entry {
    schema: Schema,
    id: EntryId,
    term: String,
    pronunciation: String,
    senses: Vec<Sense>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ParsedEntry {
    schema: Spanned<Schema>,
    id: Spanned<EntryId>,
    term: Spanned<String>,
    pronunciation: Spanned<String>,
    senses: Spanned<Vec<ParsedSense>>,
}

impl TryFrom<ParsedEntry> for Entry {
    type Error = Vec<ValidationDiagnostic>;

    fn try_from(entry: ParsedEntry) -> Result<Self, Self::Error> {
        let mut errors = Vec::new();

        if entry.term.value.trim() != entry.term.value {
            errors.push(ValidationDiagnostic::new(
                ValidationError::UntrimmedTerm,
                entry.term.referenced,
            ));
        }

        if entry.term.value.is_empty() {
            errors.push(ValidationDiagnostic::new(
                ValidationError::EmptyTerm,
                entry.term.referenced,
            ));
        }

        if entry.senses.value.is_empty() {
            errors.push(ValidationDiagnostic::new(
                ValidationError::EmptySenses,
                entry.senses.referenced,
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
            Ok(Self {
                schema: entry.schema.value,
                id: entry.id.value,
                term: entry.term.value,
                pronunciation: entry.pronunciation.value,
                senses,
            })
        } else {
            Err(errors)
        }
    }
}

impl Entry {
    pub fn sense_views(&self) -> impl Iterator<Item = SenseView<'_>> {
        self.senses.iter().map(|s| SenseView {
            id: s.id,
            term: &self.term,
            pronunciation: &self.pronunciation,
            pos: s.pos,
            definition: &s.definition,
            examples: &s.examples,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct EntryId(Uuid);

impl fmt::Display for EntryId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Schema(String);

#[derive(Debug, Deserialize)]
struct ParsedSense {
    id: Spanned<SenseId>,
    pos: Spanned<Pos>,
    definition: Spanned<String>,
    examples: Vec<Spanned<String>>,
}

#[derive(Debug, Serialize)]
pub struct Sense {
    id: SenseId,
    pos: Pos,
    definition: String,
    examples: Vec<HighlightedText>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct SenseId(Uuid);

impl TryFrom<ParsedSense> for Sense {
    type Error = Vec<ValidationDiagnostic>;

    fn try_from(sense: ParsedSense) -> Result<Self, Self::Error> {
        let mut errors = Vec::new();

        if sense.definition.value.trim() != sense.definition.value {
            errors.push(ValidationDiagnostic::new(
                ValidationError::UntrimmedDefinition {
                    sense_id: sense.id.value,
                },
                sense.definition.referenced,
            ));
        }

        if sense.definition.value.is_empty() {
            errors.push(ValidationDiagnostic::new(
                ValidationError::EmptyDefinition {
                    sense_id: sense.id.value,
                },
                sense.definition.referenced,
            ));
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

        if errors.is_empty() {
            Ok(Self {
                id: sense.id.value,
                pos: sense.pos.value,
                definition: sense.definition.value,
                examples,
            })
        } else {
            Err(errors)
        }
    }
}

impl fmt::Display for SenseId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

pub struct SenseView<'a> {
    pub id: SenseId,
    pub term: &'a str,
    pub pronunciation: &'a str,
    pub pos: Pos,
    pub definition: &'a str,
    pub examples: &'a [HighlightedText],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Pos {
    Noun,
    Verb,
    Adverb,
    Adjective,
}

impl fmt::Display for Pos {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Pos::Noun => "noun",
            Pos::Verb => "verb",
            Pos::Adverb => "adverb",
            Pos::Adjective => "adjective",
        };

        s.fmt(f)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct HighlightedText {
    parts: Vec<TextPart>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum TextPart {
    Text(String),
    Highlight(String),
}

impl HighlightedText {
    pub fn parse(input: &str) -> Result<Self, ValidationError> {
        let mut parts = Vec::new();
        let mut text_start = 0;
        let mut opening = None;

        let bytes = input.as_bytes();
        let mut i = 0;

        while i + 1 < bytes.len() {
            match &bytes[i..i + 2] {
                b"{{" => {
                    if opening.is_some() {
                        return Err(ValidationError::NestedHighlight);
                    }

                    if text_start < i {
                        parts.push(TextPart::Text(input[text_start..i].into()));
                    }

                    opening = Some(i);
                    i += 2;
                }

                b"}}" => {
                    let start = opening.take().ok_or(ValidationError::UnexpectedClose)?;

                    let content = &input[start + 2..i];

                    if content.trim().is_empty() {
                        return Err(ValidationError::EmptyHighlight);
                    }

                    parts.push(TextPart::Highlight(content.into()));

                    i += 2;
                    text_start = i;
                }

                _ => i += 1,
            }
        }

        if opening.is_some() {
            return Err(ValidationError::UnclosedHighlight);
        }

        if text_start < input.len() {
            parts.push(TextPart::Text(input[text_start..].into()));
        }

        if !parts
            .iter()
            .any(|part| matches!(part, TextPart::Highlight(_)))
        {
            return Err(ValidationError::MissingHighlight);
        }

        Ok(Self { parts })
    }

    pub fn parts(&self) -> &[TextPart] {
        &self.parts
    }

    pub fn to_markup(&self) -> String {
        let mut output = String::new();
        for part in &self.parts {
            match part {
                TextPart::Text(text) => output.push_str(text),
                TextPart::Highlight(text) => {
                    output.push_str("{{");
                    output.push_str(text);
                    output.push_str("}}");
                }
            }
        }
        output
    }
}

impl Serialize for HighlightedText {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_markup())
    }
}

#[derive(Debug)]
struct ValidationDiagnostic {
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

pub fn validate_ids(entries: &[Entry]) -> Result<(), ValidationError> {
    let mut entry_ids = HashSet::new();
    for entry in entries {
        if !entry_ids.insert(entry.id) {
            return Err(ValidationError::DuplicateEntryId { id: entry.id });
        }
    }

    let mut sense_ids = HashSet::new();
    for sense in entries.iter().flat_map(|entry| &entry.senses) {
        if !sense_ids.insert(sense.id) {
            return Err(ValidationError::DuplicateSenseId { id: sense.id });
        }
    }

    Ok(())
}

pub fn render_entry(entry: &Entry) -> Result<String, minijinja::Error> {
    let mut env = Environment::new();

    env.add_template("entry.html", include_str!("../templates/entry.html"))?;

    env.get_template("entry.html")?
        .render(context!(entry => Serde(entry)))
}

fn render_example(example: &HighlightedText) -> String {
    let mut html = String::new();

    for part in example.parts() {
        match part {
            TextPart::Text(text) => {
                html.push_str(&html_escape::encode_text(text));
            }
            TextPart::Highlight(text) => {
                write!(html, "<b>{}</b>", html_escape::encode_text(text)).unwrap();
            }
        }
    }

    html
}

pub fn export_tsv<'a>(senses: impl IntoIterator<Item = SenseView<'a>>) -> String {
    let mut result = String::new();

    for s in senses {
        let examples = s
            .examples
            .iter()
            .map(render_example)
            .collect::<Vec<_>>()
            .join("<br>");

        writeln!(
            result,
            "{}\t{}\t{}\t{}\t{}\t{}",
            s.id, s.term, s.pronunciation, s.pos, s.definition, examples,
        )
        .unwrap();
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    macro_rules! fixture {
        ($name:literal) => {
            NamedSource::new(
                $name,
                include_str!(concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/tests/fixtures/",
                    $name
                ))
                .to_owned(),
            )
        };
    }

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

    fn read_entries(input: NamedSource<String>) -> Vec<Entry> {
        let parsed: Vec<ParsedEntry> = serde_saphyr::from_str(input.inner()).unwrap();

        parsed
            .into_iter()
            .map(|entry| entry.try_into().unwrap())
            .collect()
    }

    #[test]
    fn read_entry_parses_valid_yaml() {
        let entry = read_entry(fixture!("entry.yaml")).unwrap();

        assert_eq!(entry.term, "light");
        assert_eq!(entry.senses.len(), 2);
    }

    #[test]
    fn parse_entry_preserves_yaml_fields() {
        let entry = read_entry(fixture!("entry.yaml")).unwrap();

        assert_eq!(entry.schema.0, "vocabulary/v1");
        assert_eq!(
            entry.id.0.to_string(),
            "00000000-0000-4000-8000-000000000001"
        );
        assert_eq!(entry.term, "light");
        assert_eq!(entry.pronunciation, "/laɪt/");
        assert_eq!(entry.senses.len(), 2);

        let expected_senses = [
            (
                "00000000-0000-4000-8000-000000000002",
                "noun",
                "Something that makes things visible.",
                ["Turn on the {{light}}.", "The {{light}} is bright."],
            ),
            (
                "00000000-0000-4000-8000-000000000003",
                "adjective",
                "Not heavy.",
                ["This bag is {{light}}.", "Pack {{light}} clothes."],
            ),
        ];

        for (sense, (id, pos, definition, examples)) in entry.senses.iter().zip(expected_senses) {
            assert_eq!(sense.id.0.to_string(), id);
            assert_eq!(sense.pos.to_string(), pos);
            assert_eq!(sense.definition, definition);
            assert_eq!(
                sense
                    .examples
                    .iter()
                    .map(HighlightedText::to_markup)
                    .collect::<Vec<_>>(),
                examples,
            );
        }
    }

    #[test]
    fn highlighted_text_rejects_empty_input() {
        assert!(HighlightedText::parse("").is_err());
    }

    #[test]
    fn highlighted_text_rejects_whitespace_only_highlight() {
        assert_eq!(
            HighlightedText::parse("before {{ \t   }} after"),
            Err(ValidationError::EmptyHighlight),
        );
    }

    #[test]
    fn highlighted_text_accepts_multiple_highlights() {
        let markup = "{{one}} two and {{three}}";
        let text = HighlightedText::parse(markup).unwrap();

        assert_eq!(
            text.parts(),
            [
                TextPart::Highlight("one".into()),
                TextPart::Text(" two and ".into()),
                TextPart::Highlight("three".into()),
            ],
        );
        assert_eq!(text.to_markup(), markup);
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
                sense_id: SenseId(Uuid::parse_str("00000000-0000-4000-8000-000000000002").unwrap()),
            },
        );
    }

    #[test]
    fn parse_entry_rejects_leading_definition_whitespace() {
        assert_validation_error(
            fixture!("malformed-leading-definition-whitespace.yaml"),
            ValidationError::UntrimmedDefinition {
                sense_id: SenseId(Uuid::parse_str("00000000-0000-4000-8000-000000000002").unwrap()),
            },
        );
    }

    #[test]
    fn parse_entry_rejects_trailing_definition_whitespace() {
        assert_validation_error(
            fixture!("malformed-trailing-definition-whitespace.yaml"),
            ValidationError::UntrimmedDefinition {
                sense_id: SenseId(Uuid::parse_str("00000000-0000-4000-8000-000000000002").unwrap()),
            },
        );
    }

    #[test]
    fn parse_entry_rejects_empty_second_definition() {
        assert_validation_error(
            fixture!("malformed-empty-second-definition.yaml"),
            ValidationError::EmptyDefinition {
                sense_id: SenseId(Uuid::parse_str("00000000-0000-4000-8000-000000000003").unwrap()),
            },
        );
    }

    #[test]
    fn validate_ids_accepts_unique_ids() {
        let entries = read_entries(fixture!("valid-entries.yaml"));
        validate_ids(&entries).unwrap();
    }

    #[test]
    fn validate_ids_rejects_duplicate_entry_ids() {
        let entries = read_entries(fixture!("malformed-duplicate-entry-ids.yaml"));
        let duplicate_id =
            EntryId(Uuid::parse_str("00000000-0000-4000-8000-000000000001").unwrap());

        assert_eq!(
            validate_ids(&entries),
            Err(ValidationError::DuplicateEntryId { id: duplicate_id }),
        );
    }

    #[test]
    fn validate_ids_rejects_duplicate_sense_ids_within_entry() {
        let entries = read_entries(fixture!("malformed-duplicate-sense-ids-within-entry.yaml"));
        let duplicate_id =
            SenseId(Uuid::parse_str("00000000-0000-4000-8000-000000000002").unwrap());

        assert_eq!(
            validate_ids(&entries),
            Err(ValidationError::DuplicateSenseId { id: duplicate_id }),
        );
    }

    #[test]
    fn validate_ids_rejects_duplicate_sense_ids_across_entries() {
        let entries = read_entries(fixture!(
            "malformed-duplicate-sense-ids-across-entries.yaml"
        ));
        let duplicate_id =
            SenseId(Uuid::parse_str("00000000-0000-4000-8000-000000000002").unwrap());

        assert_eq!(
            validate_ids(&entries),
            Err(ValidationError::DuplicateSenseId { id: duplicate_id }),
        );
    }
}
