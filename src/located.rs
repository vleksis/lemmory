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
    // TODO: Store sources in an arena and replace Arc with SourceId.
    // OR use refs everywhere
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

    pub fn try_map<U, E>(
        self,
        f: impl FnOnce(T) -> Result<U, E>,
    ) -> Result<Located<U>, Located<E>> {
        let Self { value, location } = self;

        f(value).locate(location)
    }

    pub fn with_value<U>(&self, value: U) -> Located<U> {
        Located {
            value,
            location: self.location.clone(),
        }
    }
}

pub trait ResultLocationExt<T, E> {
    fn locate(self, location: Location) -> Result<Located<T>, Located<E>>;
}

impl<T, E> ResultLocationExt<T, E> for Result<T, E> {
    fn locate(self, location: Location) -> Result<Located<T>, Located<E>> {
        match self {
            Ok(value) => Ok(Located { value, location }),
            Err(value) => Err(Located { value, location }),
        }
    }
}
