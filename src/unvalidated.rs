use miette::NamedSource;
use miette::SourceSpan;

use crate::vocabulary::EntryId;
use crate::vocabulary::Pos;
use crate::vocabulary::Schema;
use crate::vocabulary::SenseId;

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

#[derive(Debug)]
pub(crate) struct UnvalidatedEntry {
    pub schema: Located<Schema>,
    pub id: Located<EntryId>,
    pub term: Located<String>,
    pub pronunciation: Located<String>,
    pub senses: Located<Vec<UnvalidatedSense>>,
}

#[derive(Debug)]
pub(crate) struct UnvalidatedSense {
    pub id: Located<SenseId>,
    pub pos: Located<Pos>,
    pub definition: Located<String>,
    pub cue: Option<Located<String>>,
    pub examples: Located<Vec<Located<String>>>,
}

#[derive(Debug)]
pub(crate) struct ParsedDocument {
    pub input: NamedSource<String>,
    pub data: UnvalidatedEntry,
}

#[derive(Debug)]
pub struct UnvalidatedVocabulary {
    pub(crate) documents: Vec<ParsedDocument>,
}
