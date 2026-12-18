use super::collect;
use super::collect::collect_all;
use super::error::Errors;
use super::error::ValidationError;
use super::fields::UnvalidatedCue;
use super::fields::UnvalidatedDefinition;
use super::fields::UnvalidatedEntryId;
use super::fields::UnvalidatedPos;
use super::fields::UnvalidatedPronunciation;
use super::fields::UnvalidatedSchema;
use super::fields::UnvalidatedSenseId;
use super::fields::UnvalidatedTerm;
use super::fields::validate_examples;
use super::id_locator::IdLocator;
use crate::Word;
use crate::note::WordSense;
use crate::source::Located;
use crate::unvalidated::UnvalidatedWord;
use crate::unvalidated::UnvalidatedWordSense;

fn validate_word_sense(
    raw: UnvalidatedWordSense,
    ids: &mut IdLocator,
) -> Result<WordSense, Errors> {
    let id = raw
        .id
        .map(UnvalidatedSenseId)
        .validate()
        .inspect(|id| ids.add_sense(id.clone()));
    let pos = raw.pos.map(UnvalidatedPos).validate();
    let definition = raw.definition.map(UnvalidatedDefinition).validate();
    let cue = raw
        .cue
        .map(|l| l.map(UnvalidatedCue).validate())
        .transpose();
    let examples = validate_examples(raw.examples);

    let (id, pos, definition, cue, examples) = collect!(id, pos, definition, cue, examples)?;

    Ok(WordSense::from_validated(
        id.into_inner(),
        pos.into_inner(),
        definition.into_inner(),
        cue.map(Located::into_inner),
        examples.into_iter().map(Located::into_inner).collect(),
    ))
}

fn validate_word_senses(
    raw: Located<Vec<UnvalidatedWordSense>>,
    ids: &mut IdLocator,
) -> Result<Vec<WordSense>, Errors> {
    if raw.as_inner().is_empty() {
        return Err(Errors::one(raw.with_value(ValidationError::EmptySenses)));
    }

    collect_all(
        raw.into_inner()
            .into_iter()
            .map(|s| validate_word_sense(s, ids)),
    )
}

pub fn validate_word(raw: UnvalidatedWord, ids: &mut IdLocator) -> Result<Word, Errors> {
    let schema = raw.schema.map(UnvalidatedSchema).validate();
    let id = raw
        .id
        .map(UnvalidatedEntryId)
        .validate()
        .inspect(|id| ids.add_entry(id.clone()));
    let term = raw.term.map(UnvalidatedTerm).validate();
    let pronunciation = raw.pronunciation.map(UnvalidatedPronunciation).validate();
    let senses = validate_word_senses(raw.senses, ids);

    let (schema, id, term, pronunciation, senses) =
        collect!(schema, id, term, pronunciation, senses)?;

    Ok(Word::from_validated(
        schema.into_inner(),
        id.into_inner(),
        term.into_inner(),
        pronunciation.into_inner(),
        senses,
    ))
}
