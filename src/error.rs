use std::io;
use std::path::PathBuf;

use miette::Diagnostic;
use thiserror::Error;

use crate::input::ParseError;
use crate::validation::ValidationDiagnostic;

#[derive(Debug, Error, Diagnostic)]
#[error("Found {} errors", .errors.len())]
pub struct ErrorReport {
    #[related]
    errors: Vec<Error>,
}

#[derive(Debug, Error, Diagnostic)]
pub enum Error {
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

impl<E> From<Vec<E>> for ErrorReport
where
    Error: From<E>,
{
    fn from(errors: Vec<E>) -> Self {
        Self {
            errors: errors.into_iter().map(Error::from).collect(),
        }
    }
}
