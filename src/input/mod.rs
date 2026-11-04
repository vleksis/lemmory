use std::fs;
use std::path::Path;
use std::path::PathBuf;

use miette::NamedSource;

use crate::diagnostic::ErrCollection;
use crate::diagnostic::MyError;
use crate::vocabulary::Entry;
use crate::vocabulary::Vocabulary;

pub(crate) mod yaml;

use yaml::read_entry;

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
    let mut entries = Vec::new();

    for path in paths {
        match get_entry(path) {
            Ok(entry) => entries.push(entry),
            Err(errs) => errors.extend(errs),
        }
    }

    if errors.is_empty() {
        Ok(Vocabulary::from_entries(entries))
    } else {
        Err(ErrCollection::new(errors))
    }
}

fn get_entry(path: &Path) -> Result<Entry, Vec<MyError>> {
    let input = match load(path) {
        Ok(input) => input,
        Err(e) => {
            return Err(vec![e]);
        }
    };

    read_entry(input)
}
