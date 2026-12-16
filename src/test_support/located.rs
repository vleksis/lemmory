use std::sync::Arc;

use crate::source::Located;
use crate::source::Location;
use crate::source::Source;
use crate::source::SourceSpan;

impl<T> Located<T> {
    pub fn no_span(value: impl Into<T>) -> Self {
        Self {
            value: value.into(),
            location: Location {
                source: Arc::new(Source::new("", "".to_string())),
                span: SourceSpan::new(0.into(), 0),
            },
        }
    }
}
