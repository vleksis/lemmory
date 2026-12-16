use std::collections::HashMap;

use super::error::DiagnosticLocation;
use super::error::ValidationDiagnostic;
use super::error::ValidationError;
use crate::note::EntryId;
use crate::note::SenseId;
use crate::source::Located;
use crate::source::Location;

#[derive(Debug, Default)]
pub struct IdLocator {
    entries: HashMap<EntryId, Vec<Location>>,
    senses: HashMap<SenseId, Vec<Location>>,
}

impl IdLocator {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_entry(&mut self, entry: Located<EntryId>) {
        let Located {
            value: id,
            location,
        } = entry;
        self.entries.entry(id).or_default().push(location);
    }

    pub fn add_sense(&mut self, entry: Located<SenseId>) {
        let Located {
            value: id,
            location,
        } = entry;
        self.senses.entry(id).or_default().push(location);
    }

    pub fn check(self) -> impl Iterator<Item = ValidationDiagnostic> {
        let entries = Self::duplicates(self.entries, |id| ValidationError::DuplicateEntryId {
            id: id.to_string(),
        });
        let senses = Self::duplicates(self.senses, |id| ValidationError::DuplicateSenseId {
            id: id.to_string(),
        });
        entries.chain(senses)
    }

    pub fn duplicates<T>(
        ids: HashMap<T, Vec<Location>>,
        error: impl Fn(T) -> ValidationError,
    ) -> impl Iterator<Item = ValidationDiagnostic> {
        ids.into_iter().filter_map(move |(id, locations)| {
            if locations.len() < 2 {
                return None;
            }
            let mut locations = locations.into_iter().map(DiagnosticLocation);
            Some(ValidationDiagnostic {
                error: error(id),
                primary: locations.next()?,
                related: locations.collect(),
            })
        })
    }
}
