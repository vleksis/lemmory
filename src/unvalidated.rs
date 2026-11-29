use miette::NamedSource;

use crate::Located;
use crate::vocabulary::Pos;
use crate::vocabulary::Schema;

#[derive(Debug)]
pub(crate) struct UnvalidatedEntry {
    pub schema: Located<Schema>,
    pub id: Located<String>,
    pub term: Located<String>,
    pub pronunciation: Located<String>,
    pub senses: Located<Vec<UnvalidatedSense>>,
}

#[derive(Debug)]
pub(crate) struct UnvalidatedSense {
    pub id: Located<String>,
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
