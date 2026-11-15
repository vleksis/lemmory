use std::fs;
use std::path::Path;
use std::path::PathBuf;

use miette::NamedSource;

use crate::diagnostic::ErrCollection;
use crate::diagnostic::MyError;
use crate::validation::validate_ids;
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

pub fn get_collection(paths: &[PathBuf]) -> Result<Vocabulary, ErrCollection> {
    let mut errors = Vec::new();

    let documents = {
        let mut documents = Vec::new();
        for path in paths {
            match load(path).and_then(yaml::parse_yaml) {
                Ok(document) => documents.push(document),
                Err(err) => errors.push(err),
            }
        }

        documents
    };

    // TODO: integrate somehow
    let _ = validate_ids(&documents);

    let entries = {
        let mut entries = Vec::new();
        for document in documents {
            match document.into_entry() {
                Ok(entry) => entries.push(entry),
                Err(errs) => errors.extend(errs),
            }
        }

        entries
    };

    if errors.is_empty() {
        Ok(Vocabulary::from_entries(entries))
    } else {
        Err(ErrCollection::new(errors))
    }
}
