use std::path::Path;

use include_dir::Dir;
use include_dir::include_dir;
use miette::NamedSource;

static FIXTURES: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/tests/fixtures");

pub fn fixture(path: impl AsRef<Path>) -> NamedSource<String> {
    let path = path.as_ref();
    let file = FIXTURES
        .get_file(path)
        .unwrap_or_else(|| panic!("Expected fixture file: {}", path.display()));

    NamedSource::new(
        file.path().to_string_lossy(),
        file.contents_utf8().expect("Invalid UTF-8").to_owned(),
    )
}
