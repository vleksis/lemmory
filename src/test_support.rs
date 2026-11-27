use std::path::Path;

use include_dir::Dir;
use include_dir::DirEntry;
use include_dir::File;
use include_dir::include_dir;
use miette::NamedSource;

use crate::input::ParseError;
use crate::input::parse_yaml;
use crate::unvalidated::ParsedDocument;

static FIXTURES: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/tests/fixtures");

fn get_source(file: &'static File<'static>) -> NamedSource<String> {
    NamedSource::new(
        file.path().to_string_lossy(),
        file.contents_utf8().expect("Invalid UTF-8").to_owned(),
    )
}

pub(crate) fn fixtures(paths: &[impl AsRef<Path>]) -> Vec<NamedSource<String>> {
    collect_files(paths).into_iter().map(get_source).collect()
}

pub(crate) fn fixture(path: impl AsRef<Path>) -> NamedSource<String> {
    let path = path.as_ref();
    let file = FIXTURES
        .get_file(path)
        .unwrap_or_else(|| panic!("Expected fixture file: {}", path.display()));

    get_source(file)
}

fn collect_files(paths: &[impl AsRef<Path>]) -> Vec<&'static File<'static>> {
    let mut files = Vec::new();
    for path in paths {
        let path = path.as_ref();
        let entry = FIXTURES
            .get_entry(path)
            .unwrap_or_else(|| panic!("Fixture not found: {}", path.display()));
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

pub(crate) fn parse_fixture(path: impl AsRef<Path>) -> Result<ParsedDocument, ParseError> {
    parse_yaml(fixture(path))
}

pub(crate) fn parse_documents(paths: &[impl AsRef<Path>]) -> Vec<ParsedDocument> {
    fixtures(paths)
        .into_iter()
        .map(|source| parse_yaml(source).expect("Expected a valid YAML fixture"))
        .collect()
}
