use lemmory::ParseError;
use lemmory::ValidationDiagnostic;
use miette::Diagnostic;
use thiserror::Error;

#[derive(Debug, Error, Diagnostic)]
#[error("Found {} errors", .errors.len())]
pub(super) struct ErrorReport {
    #[related]
    errors: Vec<Error>,
}

#[derive(Debug, Error, Diagnostic)]
enum Error {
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
