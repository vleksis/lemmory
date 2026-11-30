use crate::Located;

impl<T> Located<T> {
    pub fn no_span(value: impl Into<T>) -> Self {
        Self {
            value: value.into(),
            span: None,
        }
    }
}
