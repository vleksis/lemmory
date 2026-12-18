use super::error::ValidationDiagnostic;
use super::error::ValidationError;
use super::id_locator::IdLocator;
use super::word::validate_word;
use crate::Lexicon;
use crate::UnvalidatedLexicon;
use crate::unvalidated::UnvalidatedNote;

impl UnvalidatedLexicon {
    pub fn validate(self) -> Result<Lexicon, Vec<ValidationDiagnostic>> {
        let mut entries = Vec::new();
        let mut errors = Vec::new();
        let mut ids = IdLocator::new();

        for entry in self.entries {
            match entry {
                UnvalidatedNote::Word(word) => match validate_word(word, &mut ids) {
                    Ok(word) => entries.push(word),
                    Err(errs) => errors.extend(errs.0.into_iter().map(ValidationDiagnostic::one)),
                },

                UnvalidatedNote::Expression(expression) => {
                    errors.push(ValidationDiagnostic::one(
                        expression
                            .term
                            .map(|_| ValidationError::UnsupportedExpression),
                    ));
                }
            }
        }

        errors.extend(ids.check());

        if errors.is_empty() {
            Ok(Lexicon::from_notes(entries))
        } else {
            Err(errors)
        }
    }
}
