use miette::SourceSpan;

#[derive(Debug, Clone, Copy)]
pub struct Located<T> {
    pub value: T,
    pub span: Option<SourceSpan>,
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
            span: self.span,
        }
    }

    pub fn with_value<U>(&self, value: U) -> Located<U> {
        Located {
            value,
            span: self.span,
        }
    }
}
