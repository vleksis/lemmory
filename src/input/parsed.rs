use miette::NamedSource;
use miette::SourceSpan;

use crate::diagnostic::MyError;
use crate::vocabulary::Entry;
use crate::vocabulary::EntryId;
use crate::vocabulary::Pos;
use crate::vocabulary::Schema;
use crate::vocabulary::SenseId;

#[derive(Debug)]
pub(crate) struct Located<T> {
    pub value: T,
    pub span: Option<SourceSpan>,
}

#[derive(Debug)]
pub(crate) struct ParsedEntry {
    pub schema: Located<Schema>,
    pub id: Located<EntryId>,
    pub term: Located<String>,
    pub pronunciation: Located<String>,
    pub senses: Located<Vec<ParsedSense>>,
}

#[derive(Debug)]
pub(crate) struct ParsedSense {
    pub id: Located<SenseId>,
    pub pos: Located<Pos>,
    pub definition: Located<String>,
    pub cue: Option<Located<String>>,
    pub examples: Vec<Located<String>>,
}

pub(crate) struct ParsedDocument {
    pub input: NamedSource<String>,
    pub data: ParsedEntry,
}

impl ParsedDocument {
    pub(crate) fn into_entry(self) -> Result<Entry, Vec<MyError>> {
        match Entry::try_from(self.data) {
            Ok(entry) => Ok(entry),
            Err(errors) => {
                let errors = errors
                    .into_iter()
                    .map(|error| MyError::Validation {
                        error: error.value,
                        span: error.span,
                        input: self.input.clone(),
                    })
                    .collect();
                Err(errors)
            }
        }
    }
}
