mod located;
mod read;

use miette::NamedSource;

pub use located::Located;
pub use located::Location;
pub use miette::SourceSpan;
pub type Source = NamedSource<String>;
pub use read::ReadError;
pub use read::read_source;
