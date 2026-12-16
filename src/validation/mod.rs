mod collect;
mod error;
mod fields;
mod id_locator;
mod vocabulary;
mod word;

use collect::collect;

#[cfg(test)]
mod tests;

pub use error::ValidationDiagnostic;
