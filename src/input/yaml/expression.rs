use std::sync::Arc;

use serde::Deserialize;
use serde::de::IgnoredAny;
use serde_saphyr::Spanned;

use crate::source::Source;
use crate::unvalidated::UnvalidatedExpression;
use crate::unvalidated::UnvalidatedExpressionSense;

use super::into_located::IntoLocated;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Expression {
    #[serde(rename = "type")]
    _kind: IgnoredAny,
    id: Spanned<String>,
    term: Spanned<String>,
    senses: Spanned<Vec<ExpressionSense>>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExpressionSense {
    id: Spanned<String>,
    definition: Spanned<String>,
    examples: Spanned<Vec<Spanned<String>>>,
}

impl IntoLocated for Expression {
    type Output = UnvalidatedExpression;

    fn into_located(self, source: Arc<Source>) -> Self::Output {
        UnvalidatedExpression {
            id: self.id.into_located(source.clone()),
            term: self.term.into_located(source.clone()),
            senses: self
                .senses
                .into_located(source.clone())
                .map(|inner| inner.into_located(source.clone())),
        }
    }
}

impl IntoLocated for ExpressionSense {
    type Output = UnvalidatedExpressionSense;

    fn into_located(self, source: Arc<Source>) -> Self::Output {
        UnvalidatedExpressionSense {
            id: self.id.into_located(source.clone()),
            definition: self.definition.into_located(source.clone()),
            examples: self
                .examples
                .into_located(source.clone())
                .map(|inner| inner.into_located(source.clone())),
        }
    }
}
