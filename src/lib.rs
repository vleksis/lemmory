use std::collections::HashSet;
use std::fmt;

use minijinja::value::Serde;
use minijinja::{Environment, context};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    schema: Schema,
    id: EntryId,
    term: String,
    pronunciation: String,
    senses: Vec<Sense>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct EntryId(Uuid);

impl fmt::Display for EntryId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Schema(String);

#[derive(Debug, Serialize, Deserialize)]
pub struct Sense {
    id: SenseId,
    pos: String,
    definition: String,
    examples: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct SenseId(Uuid);

impl fmt::Display for SenseId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

#[derive(Debug, Error)]
pub enum ParseEntryError {
    #[error("Failed to parse entry YAML: {0}")]
    Yaml(#[from] yaml_serde::Error),
    #[error(transparent)]
    Validation(#[from] ValidationError),
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ValidationError {
    #[error("Term should be trimmed")]
    UntrimmedTerm,
    #[error("Term cannot be empty")]
    EmptyTerm,
    #[error("Entry must have at least 1 sense")]
    EmptySenses,
    #[error("Definition for sense {sense_id} should be trimmed")]
    UntrimmedDefinition { sense_id: SenseId },
    #[error("Definition for sense {sense_id} cannot be empty")]
    EmptyDefinition { sense_id: SenseId },
    #[error("Duplicate entry ID: {id}")]
    DuplicateEntryId { id: EntryId },
    #[error("Duplicate sense ID: {id}")]
    DuplicateSenseId { id: SenseId },
}

fn validate_entry(entry: &Entry) -> Result<(), ValidationError> {
    if entry.term.trim() != entry.term {
        return Err(ValidationError::UntrimmedTerm);
    }

    if entry.term.is_empty() {
        return Err(ValidationError::EmptyTerm);
    }

    if entry.senses.is_empty() {
        return Err(ValidationError::EmptySenses);
    }

    for sense in &entry.senses {
        validate_sense(sense)?;
    }

    Ok(())
}

fn validate_sense(sense: &Sense) -> Result<(), ValidationError> {
    if sense.definition.trim() != sense.definition {
        return Err(ValidationError::UntrimmedDefinition { sense_id: sense.id });
    }

    if sense.definition.is_empty() {
        return Err(ValidationError::EmptyDefinition { sense_id: sense.id });
    }

    Ok(())
}

pub fn validate_ids(entries: &Vec<Entry>) -> Result<(), ValidationError> {
    let mut entry_ids = HashSet::new();
    for entry in entries {
        if !entry_ids.insert(entry.id) {
            return Err(ValidationError::DuplicateEntryId { id: entry.id });
        }
    }

    let mut sense_ids = HashSet::new();
    for sense in entries.iter().flat_map(|entry| &entry.senses) {
        if !sense_ids.insert(sense.id) {
            return Err(ValidationError::DuplicateSenseId { id: sense.id });
        }
    }

    Ok(())
}

pub fn get_entry(bytes: &[u8]) -> Result<Entry, ParseEntryError> {
    let entry: Entry = yaml_serde::from_slice(bytes)?;
    validate_entry(&entry)?;

    Ok(entry)
}

pub fn render_entry(entry: &Entry) -> Result<String, minijinja::Error> {
    let mut env = Environment::new();

    env.add_template("entry.html", include_str!("../templates/entry.html"))?;

    env.get_template("entry.html")?
        .render(context!(entry => Serde(entry)))
}
