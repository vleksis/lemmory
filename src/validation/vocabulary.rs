use super::error::ValidationDiagnostic;
use super::id_locator::IdLocator;
use super::word::validate_word;
use crate::Lexicon;
use crate::UnvalidatedVocabulary;

impl UnvalidatedVocabulary {
    pub fn validate(self) -> Result<Lexicon, Vec<ValidationDiagnostic>> {
        let mut entries = Vec::new();
        let mut errors = Vec::new();
        let mut ids = IdLocator::new();

        for entry in self.entries {
            match validate_word(entry, &mut ids) {
                Ok(entry) => entries.push(entry),
                Err(errs) => errors.extend(errs.0.into_iter().map(ValidationDiagnostic::one)),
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
