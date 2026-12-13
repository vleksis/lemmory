use std::path::Path;

use assert_cmd::Command;
use assert_cmd::cargo::cargo_bin_cmd;

#[track_caller]
pub fn cli() -> Command {
    cargo_bin_cmd!("lemmory")
}

#[test]
fn published_decks_are_valid() {
    let decks = Path::new(env!("CARGO_MANIFEST_DIR")).join("decks");

    cli()
        .arg("validate")
        .arg("-r")
        .arg(decks)
        .assert()
        .success();
}

#[test]
fn validate_recursively_reads_deck_ignored_by_git() {
    let repo = tempfile::tempdir().unwrap();
    // The walker checks for a Git repository before applying .gitignore rules.
    std::fs::create_dir(repo.path().join(".git")).unwrap();

    let local = repo.path().join("local");
    let deck = local.join("deck");
    std::fs::create_dir_all(&deck).unwrap();
    std::fs::write(local.join(".gitignore"), "*\n").unwrap();
    std::fs::write(
        deck.join("entry.yaml"),
        include_bytes!("fixtures/valid-missing-cue.yaml"),
    )
    .unwrap();

    cli().arg("validate").arg("-r").arg(deck).assert().success();
}
