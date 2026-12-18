use std::sync::Arc;

use serde::Deserialize;
use serde_saphyr::Spanned;

use crate::source::Source;
use crate::unvalidated::UnvalidatedWord;
use crate::unvalidated::UnvalidatedWordSense;

use super::into_located::IntoLocated;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct YamlEntry {
    schema: Spanned<String>,
    id: Spanned<String>,
    term: Spanned<String>,
    pronunciation: Spanned<String>,
    senses: Spanned<Vec<YamlSense>>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct YamlSense {
    id: Spanned<String>,
    pos: Spanned<String>,
    definition: Spanned<String>,
    cue: Option<Spanned<String>>,
    examples: Spanned<Vec<Spanned<String>>>,
}

impl IntoLocated for YamlEntry {
    type Output = UnvalidatedWord;

    fn into_located(self, source: Arc<Source>) -> Self::Output {
        UnvalidatedWord {
            schema: self.schema.into_located(source.clone()),
            id: self.id.into_located(source.clone()),
            term: self.term.into_located(source.clone()),
            pronunciation: self.pronunciation.into_located(source.clone()),
            senses: self
                .senses
                .into_located(source.clone())
                .map(|inner| inner.into_located(source.clone())),
        }
    }
}

impl IntoLocated for YamlSense {
    type Output = UnvalidatedWordSense;

    fn into_located(self, source: Arc<Source>) -> Self::Output {
        UnvalidatedWordSense {
            id: self.id.into_located(source.clone()),
            pos: self.pos.into_located(source.clone()),
            definition: self.definition.into_located(source.clone()),
            cue: self.cue.into_located(source.clone()),
            examples: self
                .examples
                .into_located(source.clone())
                .map(|inner| inner.into_located(source.clone())),
        }
    }
}
