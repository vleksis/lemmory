use crate::Located;

impl<T> Located<T> {
    pub fn no_span(value: T) -> Self {
        Self { value, span: None }
    }
}
