use include_dir::Dir;
use include_dir::DirEntry;
use include_dir::File;
use include_dir::include_dir;
use miette::NamedSource;

use crate::MyError;
use crate::input::yaml::ParsedDocument;
use crate::vocabulary::Entry;

static FIXTURES: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/tests/fixtures");

fn get_source(file: &'static File<'static>) -> NamedSource<String> {
    NamedSource::new(
        file.path().to_string_lossy(),
        file.contents_utf8().expect("Invalid UTF-8").to_owned(),
    )
}

pub(crate) fn fixtures(paths: &[&str]) -> Vec<NamedSource<String>> {
    collect_files(paths).into_iter().map(get_source).collect()
}

pub(crate) fn fixture(path: &str) -> NamedSource<String> {
    let file = FIXTURES
        .get_file(path)
        .unwrap_or_else(|| panic!("Expected fixture file: {}", path));

    get_source(file)
}

fn collect_files(paths: &[&str]) -> Vec<&'static File<'static>> {
    let mut files = Vec::new();
    for path in paths {
        let entry = FIXTURES
            .get_entry(path)
            .unwrap_or_else(|| panic!("Fixture not found: {}", path));
        collect_files_inner(entry, &mut files);
    }

    files.sort_by(|a, b| a.path().cmp(b.path()));
    files.dedup_by(|a, b| a.path() == b.path());

    files
}

fn collect_files_inner(entry: &'static DirEntry<'static>, files: &mut Vec<&'static File<'static>>) {
    match entry {
        DirEntry::Dir(dir) => {
            for e in dir.entries() {
                collect_files_inner(e, files)
            }
        }
        DirEntry::File(f) => files.push(f),
    }
}

fn parse_source(source: NamedSource<String>) -> Result<Entry, Vec<MyError>> {
    ParsedDocument::parse(source)
        .map_err(|e| vec![e])?
        .into_entry()
}

pub(crate) fn parse_fixture(path: &str) -> Result<Entry, Vec<MyError>> {
    parse_source(fixture(path))
}

pub(crate) fn parse_fixtures(paths: &[&str]) -> Result<Vec<Entry>, Vec<MyError>> {
    let mut entries = Vec::new();
    let mut errors = Vec::new();

    for source in fixtures(paths) {
        match parse_source(source) {
            Ok(entry) => entries.push(entry),
            Err(mut errs) => errors.append(&mut errs),
        }
    }

    if errors.is_empty() {
        Ok(entries)
    } else {
        Err(errors)
    }
}
