use std::io;
use std::path::PathBuf;

use miette::Diagnostic;
use thiserror::Error;

use crate::input::ParseError;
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

    #[error(transparent)]
    #[diagnostic(transparent)]
    Parse(#[from] ParseError),

    #[error(transparent)]
    #[diagnostic(transparent)]
    Validation(#[from] ValidationDiagnostic),
}
