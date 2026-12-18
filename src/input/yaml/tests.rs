use super::parse_yaml;
use crate::test_support::UnvalidatedEntryValues;
use crate::test_support::UnvalidatedSenseValues;
use crate::test_support::fixture;
use crate::unvalidated::UnvalidatedExpression;
use crate::unvalidated::UnvalidatedNote;
use crate::unvalidated::UnvalidatedWord;

#[track_caller]
fn extract_word(note: UnvalidatedNote) -> UnvalidatedWord {
    match note {
        UnvalidatedNote::Word(word) => word,
        _ => panic!("Expected a word, got {note:?}"),
    }
}

#[track_caller]
fn extract_expression(note: UnvalidatedNote) -> UnvalidatedExpression {
    match note {
        UnvalidatedNote::Expression(expression) => expression,
        _ => panic!("Expected an expression, got {note:?}"),
    }
}

#[test]
fn parse_yaml_preserves_fields() {
    let note = parse_yaml(fixture("valid-all-fields.yaml")).expect("Valid yaml must be accepted");
    let actual = extract_word(note);

    let expected = UnvalidatedEntryValues {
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
fn parse_word_preserves_cue() {
    let note = parse_yaml(fixture("valid-cue.yaml")).unwrap();
    let word = extract_word(note);
    let cue = word.senses.value[0].cue.as_ref().unwrap();
    assert_eq!(cue.value, "electricity");
}

#[test]
fn parse_word_accepts_missing_cue() {
    let note = parse_yaml(fixture("valid-missing-cue.yaml")).unwrap();
    let word = extract_word(note);
    assert!(word.senses.value[0].cue.is_none());
}

#[test]
fn parse_word_accepts_null_cue() {
    let note = parse_yaml(fixture("valid-null-cue.yaml")).unwrap();
    let word = extract_word(note);
    assert!(word.senses.value[0].cue.is_none());
}

#[test]
fn parse_expression_preserves_fields() {
    let note = parse_yaml(fixture("valid-expression.yaml")).expect("Valid YAML must be accepted");
    let expression = extract_expression(note);

    // it is temporary just asserts
    assert_eq!(expression.id.value, "00000000-0000-4000-8000-000000000001");
    assert_eq!(expression.term.value, "in earnest");
    assert_eq!(expression.senses.value.len(), 1);

    let sense = &expression.senses.value[0];
    let definition = "In a serious and determined way.";
    assert_eq!(sense.id.value, "00000000-0000-4000-8000-000000000002");
    assert_eq!(sense.definition.value, definition);
    assert_eq!(sense.examples.value.len(), 1);
    assert_eq!(
        sense.examples.value[0].value,
        "They began negotiating {{in earnest}} on Monday.",
    );
}
