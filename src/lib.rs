#![allow(clippy::result_large_err)] // TODO: Reduce error size

mod example;
mod export;
mod input;
mod lexicon;
mod note;
mod source;
mod unvalidated;
mod validation;
pub mod web;

pub use example::ExampleError;
pub use example::ExamplePart;
pub use example::ExampleText;
pub use export::export_tsv;
pub use input::ParseError;
pub use input::parse;
pub use lexicon::Lexicon;
pub use note::Word;
pub use source::ReadError;
pub use source::read_source;
pub use unvalidated::UnvalidatedVocabulary;
pub use validation::ValidationDiagnostic;

#[cfg(test)]
mod test_support;
