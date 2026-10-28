use std::collections::HashSet;

use anyhow::bail;
use minijinja::value::Serde;
use minijinja::{Environment, context};
use serde::{Deserialize, Serialize};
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

fn validate_entry(entry: &Entry) -> Result<(), anyhow::Error> {
    if entry.term.trim() != entry.term {
        bail!("Term should be trimmed");
    }

    if entry.term.is_empty() {
        bail!("Term cannot be empty");
    }

    if entry.senses.is_empty() {
        bail!("Entry must have at least 1 sense");
    }

    for sense in &entry.senses {
        validate_sense(sense)?;
    }

    Ok(())
}

fn validate_sense(sense: &Sense) -> Result<(), anyhow::Error> {
    if sense.definition.trim() != sense.definition {
        bail!("Definition should be trimmed");
    }

    if sense.definition.is_empty() {
        bail!("Definition cannot be empty");
    }

    Ok(())
}

pub fn validate_ids(entries: &Vec<Entry>) -> Result<(), anyhow::Error> {
    let is_entry_id_uniq = {
        let mut seen = HashSet::new();
        entries.iter().all(|e| seen.insert(e.id))
    };

    if !is_entry_id_uniq {
        bail!("Entry ids are not unique");
    }

    let is_sense_id_uniq = {
        let mut seen = HashSet::new();
        entries
            .iter()
            .flat_map(|e| &e.senses)
            .all(|s| seen.insert(s.id))
    };

    if !is_sense_id_uniq {
        bail!("Sense ids are not unique");
    }

    Ok(())
}

pub fn get_entry(bytes: &[u8]) -> Result<Entry, anyhow::Error> {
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
