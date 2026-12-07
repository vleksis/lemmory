use miette::NamedSource;

use super::ParseError;
use super::parse_yaml;
use crate::unvalidated::UnvalidatedVocabulary;

pub fn parse(sources: Vec<NamedSource<String>>) -> Result<UnvalidatedVocabulary, Vec<ParseError>> {
    let mut errors = Vec::new();
    let mut documents = Vec::new();

    for source in sources {
        match parse_yaml(source) {
            Ok(document) => documents.push(document),
            Err(err) => errors.push(err),
        }
    }

    if errors.is_empty() {
        Ok(UnvalidatedVocabulary { entries: documents })
    } else {
        Err(errors)
    }
}
