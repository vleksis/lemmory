use std::fs;
use std::io;
use std::path::Path;
use std::path::PathBuf;

use miette::Diagnostic;
use miette::NamedSource;
use thiserror::Error;

use crate::input::ParseError;
use crate::input::parse_yaml;
use crate::unvalidated::UnvalidatedVocabulary;

#[derive(Debug, Error, Diagnostic)]
#[error("Failed to read {}", .path.display())]
pub struct ReadError {
    path: PathBuf,
    #[source]
    source: io::Error,
}

pub fn read_source(path: impl AsRef<Path>) -> Result<NamedSource<String>, ReadError> {
    let path = path.as_ref();

    let source = fs::read_to_string(path).map_err(|source| ReadError {
        path: path.to_owned(),
        source,
    })?;

    Ok(NamedSource::new(path.display().to_string(), source))
}

pub fn load_unvalidated(
    sources: Vec<NamedSource<String>>,
) -> Result<UnvalidatedVocabulary, Vec<ParseError>> {
    let mut errors = Vec::new();
    let mut documents = Vec::new();

    for source in sources {
        match parse_yaml(source) {
            Ok(document) => documents.push(document),
            Err(err) => errors.push(err),
        }
    }

    if errors.is_empty() {
        Ok(UnvalidatedVocabulary { entries: documents })
    } else {
        Err(errors)
    }
}
