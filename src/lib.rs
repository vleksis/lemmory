#![allow(clippy::result_large_err)] // TODO: Reduce error size

mod example;
mod export;
mod input;
mod note;
mod source;
mod unvalidated;
mod validation;
mod vocabulary;
pub mod web;

pub use example::ExampleError;
pub use example::ExamplePart;
pub use example::ExampleText;
pub use export::export_tsv;
pub use input::ParseError;
pub use input::parse;
pub use note::Entry;
pub(crate) use source::Located;
pub use source::ReadError;
pub use source::read_source;
pub use unvalidated::UnvalidatedVocabulary;
pub use validation::TextField;
pub use validation::TextViolation;
pub use validation::ValidationDiagnostic;
pub use validation::ValidationError;
pub use vocabulary::Vocabulary;

#[cfg(test)]
mod test_support;
