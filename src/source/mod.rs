mod located;

use miette::NamedSource;

pub use located::Located;
pub use located::Location;
pub use miette::SourceSpan;
pub type Source = NamedSource<String>;
