use super::parse_yaml;
use crate::test_support::UnvalidatedEntryValues;
use crate::test_support::UnvalidatedSenseValues;
use crate::test_support::fixture;

#[test]
fn parse_yaml_preserves_fields() {
    let actual = parse_yaml(fixture("valid-all-fields.yaml")).expect("Valid yaml must be accepted");

    let expected = UnvalidatedEntryValues {
        schema: "vocabulary/v1",
        id: "00000000-0000-4000-8000-000000000001",
        term: "light",
        pronunciation: "/laɪt/",
        senses: vec![
            UnvalidatedSenseValues {
                id: "00000000-0000-4000-8000-000000000002",
                pos: "noun",
                definition: "Something that makes things visible.",
                cue: Some("Illumination"),
                examples: vec!["Turn on the {{light}}.", "The {{light}} is bright."],
            },
            UnvalidatedSenseValues {
                id: "00000000-0000-4000-8000-000000000003",
                pos: "adjective",
                definition: "Not heavy.",
                cue: None,
                examples: vec!["This bag is {{light}}.", "Pack {{light}} clothes."],
            },
        ],
    };

    assert_eq!(actual.values(), expected);
}

#[test]
fn parse_entry_rejects_malformed_yaml() {
    parse_yaml(fixture("malformed-yaml.yaml")).unwrap_err();
}

#[test]
fn parse_entry_rejects_missing_pronunciation() {
    parse_yaml(fixture("malformed-missing-pronunciation.yaml")).unwrap_err();
}

#[test]
fn parse_entry_rejects_unknown_field() {
    parse_yaml(fixture("malformed-unknown-field.yaml")).unwrap_err();
}

#[test]
fn parse_entry_preserves_cue() {
    let document = parse_yaml(fixture("valid-cue.yaml")).unwrap();
    let cue = document.senses.value[0].cue.as_ref().unwrap();
    assert_eq!(cue.value, "electricity");
}

#[test]
fn parse_entry_accepts_missing_cue() {
    let document = parse_yaml(fixture("valid-missing-cue.yaml")).unwrap();
    assert!(document.senses.value[0].cue.is_none());
}

#[test]
fn parse_entry_accepts_null_cue() {
    let document = parse_yaml(fixture("valid-null-cue.yaml")).unwrap();
    assert!(document.senses.value[0].cue.is_none());
}
