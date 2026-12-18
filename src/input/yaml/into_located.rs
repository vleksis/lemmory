use std::sync::Arc;

use serde_saphyr::Span;
use serde_saphyr::Spanned;

use crate::source::Located;
use crate::source::Location;
use crate::source::Source;
use crate::source::SourceSpan;

pub(crate) trait IntoLocated {
    type Output;

    fn into_located(self, source: Arc<Source>) -> Self::Output;
}

impl<T> IntoLocated for Spanned<T> {
    type Output = Located<T>;

    fn into_located(self, source: Arc<Source>) -> Self::Output {
        let value = self.value;
        let span = into_span(self.referenced.span());
        let location = Location { source, span };

        Located { value, location }
    }
}

impl<T: IntoLocated> IntoLocated for Option<T> {
    type Output = Option<T::Output>;

    fn into_located(self, source: Arc<Source>) -> Self::Output {
        self.map(|s| s.into_located(source))
    }
}

impl<T: IntoLocated> IntoLocated for Vec<T> {
    type Output = Vec<T::Output>;

    fn into_located(self, source: Arc<Source>) -> Self::Output {
        self.into_iter()
            .map(|spanned| spanned.into_located(source.clone()))
            .collect()
    }
}

pub fn into_span(span: Span) -> SourceSpan {
    span.byte_offset()
        .zip(span.byte_len())
        .and_then(|(offset, len)| {
            let offset = usize::try_from(offset).ok()?;
            let len = usize::try_from(len).ok()?;
            Some((offset, len).into())
        })
        .unwrap()
}
