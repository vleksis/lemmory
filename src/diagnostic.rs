use std::io;
use std::path::PathBuf;

use miette::Diagnostic;
use miette::NamedSource;
use miette::SourceSpan;
use thiserror::Error;

use crate::validation::ValidationDiagnostic;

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

impl From<Vec<ValidationDiagnostic>> for ErrCollection {
    fn from(errors: Vec<ValidationDiagnostic>) -> Self {
        Self::new(errors.into_iter().map(MyError::from).collect())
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

    #[error(transparent)]
    #[diagnostic(transparent)]
    Validation(#[from] ValidationDiagnostic),
}
