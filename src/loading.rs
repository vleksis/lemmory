use std::fs;
use std::path::Path;

use miette::NamedSource;

use crate::diagnostic::ErrCollection;
use crate::diagnostic::MyError;
use crate::input::parse_yaml;
use crate::unvalidated::UnvalidatedVocabulary;

pub fn read_source(path: &Path) -> Result<NamedSource<String>, MyError> {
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
) -> Result<UnvalidatedVocabulary, ErrCollection> {
    let mut errors = Vec::new();
    let mut documents = Vec::new();

    for source in sources {
        match parse_yaml(source) {
            Ok(document) => documents.push(document),
            Err(err) => errors.push(err.into()),
        }
    }

    if errors.is_empty() {
        Ok(UnvalidatedVocabulary { documents })
    } else {
        Err(ErrCollection::new(errors))
    }
}
