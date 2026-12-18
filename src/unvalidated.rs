use crate::source::Located;

#[derive(Debug)]
pub(crate) struct UnvalidatedWord {
    pub schema: Located<String>,
    pub id: Located<String>,
    pub term: Located<String>,
    pub pronunciation: Located<String>,
    pub senses: Located<Vec<UnvalidatedWordSense>>,
}

#[derive(Debug)]
pub(crate) struct UnvalidatedWordSense {
    pub id: Located<String>,
    pub pos: Located<String>,
    pub definition: Located<String>,
    pub cue: Option<Located<String>>,
    pub examples: Located<Vec<Located<String>>>,
}

#[derive(Debug)]
pub struct UnvalidatedLexicon {
    pub(crate) entries: Vec<UnvalidatedWord>,
}
