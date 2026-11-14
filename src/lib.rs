#![allow(clippy::result_large_err)] // TODO: Reduce error size

mod diagnostic;
mod export;
mod highlighted_text;
mod input;
mod preview;
mod validation;
mod vocabulary;

pub use diagnostic::ErrCollection;
pub use diagnostic::MyError;
pub use export::export_tsv;
pub use highlighted_text::HighlightedText;
pub use highlighted_text::TextPart;
pub use input::get_collection;
pub use preview::render_html;
pub use validation::TextField;
pub use validation::TextViolation;
pub use validation::ValidationError;
pub use vocabulary::Entry;
pub use vocabulary::EntryId;
pub use vocabulary::Pos;
pub use vocabulary::Schema;
pub use vocabulary::Sense;
pub use vocabulary::SenseId;
pub use vocabulary::SenseView;
pub use vocabulary::Vocabulary;
pub use vocabulary::validate_ids;

#[cfg(test)]
mod test_support;
