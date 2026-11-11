use miette::NamedSource;

use crate::MyError;
use crate::input::yaml::ParsedDocument;
use crate::input::yaml::ParsedEntry;
use crate::vocabulary::Entry;

macro_rules! fixture {
    ($name:literal) => {
        miette::NamedSource::new(
            $name,
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/tests/fixtures/",
                $name
            ))
            .to_owned(),
        )
    };
}

pub(crate) use fixture;

pub(crate) fn read_entry(input: NamedSource<String>) -> Result<Entry, Vec<MyError>> {
    ParsedDocument::parse(input)
        .map_err(|e| vec![e])?
        .into_entry()
}

pub(crate) fn read_entries(input: NamedSource<String>) -> Vec<Entry> {
    let parsed: Vec<ParsedEntry> = serde_saphyr::from_str(input.inner()).unwrap();

    parsed
        .into_iter()
        .map(|entry| entry.try_into().unwrap())
        .collect()
}
