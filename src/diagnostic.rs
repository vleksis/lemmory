use std::io;
use std::path::PathBuf;

use miette::Diagnostic;
use miette::NamedSource;
use miette::SourceSpan;
use thiserror::Error;

use crate::validation::ValidationError;

#[derive(Debug, Error, Diagnostic)]
#[error("Found {} errors", .errors.len())]
pub struct ErrCollection {
    #[related]
    errors: Vec<MyError>,
}

impl ErrCollection {
    pub(crate) fn new(errors: Vec<MyError>) -> Self {
        Self { errors }
    }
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
