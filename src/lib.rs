#![allow(clippy::result_large_err)] // TODO: Reduce error size

mod error;
mod example;
mod export;
mod input;
mod loading;
mod located;
pub mod preview;
mod unvalidated;
mod validation;
mod vocabulary;
pub mod web;

pub use error::Error;
pub use error::ErrorReport;
pub use example::ExampleError;
pub use example::ExamplePart;
pub use example::ExampleText;
pub use export::export_tsv;
pub use input::ParseError;
pub use loading::ReadError;
pub use loading::load_unvalidated;
pub use loading::read_source;
pub(crate) use located::Located;
pub use unvalidated::UnvalidatedVocabulary;
pub use validation::TextField;
pub use validation::TextViolation;
pub use validation::ValidationDiagnostic;
pub use validation::ValidationError;
pub use vocabulary::Entry;
pub use vocabulary::EntryId;
pub use vocabulary::Pos;
pub use vocabulary::Schema;
pub use vocabulary::Sense;
pub use vocabulary::SenseId;
pub use vocabulary::SenseView;
pub use vocabulary::Vocabulary;

#[cfg(test)]
mod test_support;
