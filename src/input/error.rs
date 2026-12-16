use crate::source::Source;
use crate::source::SourceSpan;
use miette::Diagnostic;
use thiserror::Error;

#[derive(Debug, Error, Diagnostic)]
#[error("Invalid {format} in {}", .input.name())]
pub struct ParseError {
    pub(super) format: &'static str,

    #[source]
    pub(super) source: Box<dyn std::error::Error + Send + Sync>,

    #[source_code]
    pub(super) input: Source,

    #[label]
    pub(super) span: Option<SourceSpan>,
}
