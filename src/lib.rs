#![allow(clippy::result_large_err)] // TODO: Reduce error size

mod diagnostic;
mod export;
mod highlighted_text;
mod input;
mod loading;
mod located;
pub mod preview;
mod unvalidated;
mod validation;
mod vocabulary;
pub mod web;

pub use diagnostic::ErrCollection;
pub use diagnostic::MyError;
pub use export::export_tsv;
pub use highlighted_text::HighlightedText;
pub use highlighted_text::HighlightedTextError;
pub use highlighted_text::TextPart;
pub use input::ParseError;
pub use loading::load_unvalidated;
pub use loading::read_source;
pub(crate) use located::Located;
pub use preview::render_html;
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
