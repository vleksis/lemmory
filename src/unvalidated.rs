use crate::source::Located;

#[derive(Debug)]
pub(crate) struct UnvalidatedWord {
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
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "Expression validation is not implemented yet.")
)]
pub(crate) struct UnvalidatedExpression {
    pub id: Located<String>,
    pub term: Located<String>,
    pub senses: Located<Vec<UnvalidatedExpressionSense>>,
}

#[derive(Debug)]
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "Expression validation is not implemented yet.")
)]
pub(crate) struct UnvalidatedExpressionSense {
    pub id: Located<String>,
    pub definition: Located<String>,
    pub examples: Located<Vec<Located<String>>>,
}

#[derive(Debug)]
pub(crate) enum UnvalidatedNote {
    Word(UnvalidatedWord),
    Expression(UnvalidatedExpression),
}

#[derive(Debug)]
pub struct UnvalidatedLexicon {
    pub(crate) entries: Vec<UnvalidatedNote>,
}
