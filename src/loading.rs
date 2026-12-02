use std::fs;
use std::path::Path;

use miette::NamedSource;

use crate::ParseError;
use crate::diagnostic::MyError;
use crate::input::parse_yaml;
use crate::unvalidated::UnvalidatedVocabulary;

pub fn read_source(path: impl AsRef<Path>) -> Result<NamedSource<String>, MyError> {
    let path = path.as_ref();

    let source = match fs::read_to_string(path) {
        Ok(source) => source,
        Err(e) => {
            return Err(MyError::Io {
                path: path.to_owned(),
                source: e,
            });
        }
    };

    Ok(NamedSource::new(path.display().to_string(), source))
}

pub fn load_unvalidated(
    sources: Vec<NamedSource<String>>,
) -> Result<UnvalidatedVocabulary, Vec<ParseError>> {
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
