use std::sync::Arc;

use super::into_located::IntoLocated;
use crate::source::Source;
use crate::unvalidated::UnvalidatedNote;

use super::expression::Expression;
use super::word::Word;

pub enum Note {
    Word(Word),
    Expression(Expression),
}

impl IntoLocated for Note {
    type Output = UnvalidatedNote;

    fn into_located(self, source: Arc<Source>) -> Self::Output {
        match self {
            Note::Word(word) => UnvalidatedNote::Word(word.into_located(source)),
            Note::Expression(expression) => {
                UnvalidatedNote::Expression(expression.into_located(source))
            }
        }
    }
}
