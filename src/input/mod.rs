use std::fs;
use std::path::Path;
use std::path::PathBuf;

use miette::NamedSource;

use crate::diagnostic::ErrCollection;
use crate::diagnostic::MyError;
use crate::input::parsed::UnvalidatedVocabulary;
use crate::vocabulary::Vocabulary;

pub(crate) mod parsed;
pub(crate) mod yaml;

fn load(path: &Path) -> Result<NamedSource<String>, MyError> {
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

fn load_collection(paths: &[PathBuf], errors: &mut Vec<MyError>) -> UnvalidatedVocabulary {
    let mut documents = Vec::new();

    for path in paths {
        match load(path).and_then(yaml::parse_yaml) {
            Ok(document) => documents.push(document),
            Err(err) => errors.push(err),
        }
    }

    UnvalidatedVocabulary { documents }
}

pub fn get_collection(paths: &[PathBuf]) -> Result<Vocabulary, ErrCollection> {
    let mut errors = Vec::new();

    let voc = load_collection(paths, &mut errors);

    match voc.validate() {
        Ok(voc) => {
            if errors.is_empty() {
                Ok(voc)
            } else {
                Err(ErrCollection::new(errors))
            }
        }
        Err(e) => {
            errors.extend(e.into_iter().map(MyError::from));
            Err(ErrCollection::new(errors))
        }
    }
}
