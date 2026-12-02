use std::sync::Arc;

use miette::NamedSource;
use miette::SourceSpan;

#[derive(Debug, Clone)]
pub struct Located<T> {
    pub value: T,
    pub location: Location,
}

pub type Source = NamedSource<String>;

#[derive(Debug, Clone)]
pub struct Location {
    pub source: Arc<NamedSource<String>>,
    pub span: SourceSpan,
}

impl<T> Located<T> {
    pub fn as_inner(&self) -> &T {
        &self.value
    }

    pub fn into_inner(self) -> T {
        self.value
    }

    pub fn map<U>(self, f: impl FnOnce(T) -> U) -> Located<U> {
        Located {
            value: f(self.value),
            location: self.location,
        }
    }

    pub fn with_value<U>(&self, value: U) -> Located<U> {
        Located {
            value,
            location: self.location.clone(),
        }
    }
}
