use crate::Located;

#[derive(Debug)]
pub(crate) struct UnvalidatedSchema(pub(crate) String);

#[derive(Debug)]
pub(crate) struct UnvalidatedEntry {
    pub schema: Located<UnvalidatedSchema>,
    pub id: Located<String>,
    pub term: Located<String>,
    pub pronunciation: Located<String>,
    pub senses: Located<Vec<UnvalidatedSense>>,
}

#[derive(Debug)]
pub(crate) struct UnvalidatedSense {
    pub id: Located<String>,
    pub pos: Located<String>,
    pub definition: Located<String>,
    pub cue: Option<Located<String>>,
    pub examples: Located<Vec<Located<String>>>,
}

#[derive(Debug)]
pub struct UnvalidatedVocabulary {
    pub(crate) entries: Vec<UnvalidatedEntry>,
}
