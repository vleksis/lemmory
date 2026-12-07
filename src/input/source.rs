use std::path::Path;
use std::path::PathBuf;

use miette::Diagnostic;
use miette::NamedSource;
use thiserror::Error;

#[derive(Debug, Error, Diagnostic)]
#[error("Failed to read {}", .path.display())]
pub struct ReadError {
    path: PathBuf,
    #[source]
    source: std::io::Error,
}

pub fn read_source(path: impl AsRef<Path>) -> Result<NamedSource<String>, ReadError> {
    let path = path.as_ref();

    let source = std::fs::read_to_string(path).map_err(|source| ReadError {
        path: path.to_owned(),
        source,
    })?;

    Ok(NamedSource::new(path.display().to_string(), source))
}
