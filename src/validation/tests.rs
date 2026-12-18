use super::error::TextField;
use super::error::TextViolation;
use super::error::ValidationDiagnostic;
use super::error::ValidationError;
use crate::UnvalidatedLexicon;
use crate::note::Pos;
use crate::unvalidated::UnvalidatedWord;
use crate::unvalidated::UnvalidatedWordSense;

#[track_caller]
fn assert_error(errors: Vec<ValidationDiagnostic>, expected: ValidationError) {
    let errors: Vec<_> = errors
        .into_iter()
        .map(|diagnostic| diagnostic.error)
        .collect();
    assert_eq!(errors, [expected]);
}

#[test]
fn validate_entry_rejects_unsupported_schema() {
    let errors = UnvalidatedWord::valid_default()
        .with_schema("vocabulary/unsupported")
        .into_vocabulary()
        .validate()
        .expect_err("Unsupported schema version must be rejected");

    assert_error(errors, ValidationError::UnsupportedSchema);
}

#[test]
fn validate_entry_rejects_empty_schema() {
    let errors = UnvalidatedWord::valid_default()
        .with_schema("")
        .into_vocabulary()
        .validate()
        .expect_err("Empty schema must be rejected");

    assert_error(
        errors,
        ValidationError::InvalidText {
            field: TextField::Schema,
            violation: TextViolation::Empty,
        },
    );
}

#[test]
fn validate_entry_rejects_untrimmed_schema() {
    let errors = UnvalidatedWord::valid_default()
        .with_schema("vocabulary/v1 ")
        .into_vocabulary()
        .validate()
        .expect_err("Schema with trailing whitespace must be rejected");

    assert_error(
        errors,
        ValidationError::InvalidText {
            field: TextField::Schema,
            violation: TextViolation::Untrimmed,
        },
    );
}

#[test]
fn validate_entry_rejects_entry_non_a_uuid() {
    let errors = UnvalidatedWord::valid_default()
        .with_id("not-a-uuid")
        .into_vocabulary()
        .validate()
        .expect_err("Non UUID entry id must be rejected");

    assert_error(errors, ValidationError::InvalidUuidV4);
}

#[test]
fn validate_entry_rejects_entry_wrong_version_uuid() {
    let errors = UnvalidatedWord::valid_default()
        .with_id("00000000-0000-7000-8000-000000000000")
        .into_vocabulary()
        .validate()
        .expect_err("Wrong version UUID entry id must be rejected");

    assert_error(errors, ValidationError::InvalidUuidV4);
}

#[test]
fn validate_entry_rejects_uppercase_uuid() {
    let errors = UnvalidatedWord::valid_default()
        .with_id("01234567-89AB-4CDE-8FAB-0123456789AB")
        .into_vocabulary()
        .validate()
        .expect_err("Uppercase UUID entry id must be rejected");

    assert_error(
        errors,
        ValidationError::NonCanonicalUuid {
            expected: uuid::uuid!("01234567-89ab-4cde-8fab-0123456789ab"),
        },
    );
}

#[test]
fn validate_entry_rejects_entry_wrong_variant_uuid() {
    let errors = UnvalidatedWord::valid_default()
        .with_id("00000000-0000-4000-0000-000000000000")
        .into_vocabulary()
        .validate()
        .expect_err("Wrong variant UUID entry id must be rejected");

    assert_error(errors, ValidationError::InvalidUuidV4);
}

#[test]
fn validate_entry_rejects_entry_nil_uuid() {
    let errors = UnvalidatedWord::valid_default()
        .with_id("00000000-0000-0000-0000-000000000000")
        .into_vocabulary()
        .validate()
        .expect_err("Nil UUID entry id must be rejected");

    assert_error(errors, ValidationError::InvalidUuidV4);
}

#[test]
fn validate_entry_rejects_malformed_sense_id() {
    let errors = UnvalidatedWord::valid_default()
        .with_senses([UnvalidatedWordSense::valid_default().with_id("not-a-uuid")])
        .into_vocabulary()
        .validate()
        .expect_err("Non UUID sense id must be rejected");

    assert_error(errors, ValidationError::InvalidUuidV4);
}

#[test]
fn validate_entry_rejects_wrong_sense_id_version() {
    let errors = UnvalidatedWord::valid_default()
        .with_senses([
            UnvalidatedWordSense::valid_default().with_id("00000000-0000-7000-8000-000000000000")
        ])
        .into_vocabulary()
        .validate()
        .expect_err("Wrong version UUID sense id must be rejected");

    assert_error(errors, ValidationError::InvalidUuidV4);
}

#[test]
fn validate_entry_rejects_uppercase_sense_id() {
    let errors = UnvalidatedWord::valid_default()
        .with_senses([
            UnvalidatedWordSense::valid_default().with_id("01234567-89AB-4CDE-8FAB-0123456789AB")
        ])
        .into_vocabulary()
        .validate()
        .expect_err("Uppercase UUID sense id must be rejected");

    assert_error(
        errors,
        ValidationError::NonCanonicalUuid {
            expected: uuid::uuid!("01234567-89ab-4cde-8fab-0123456789ab"),
        },
    );
}

#[test]
fn validate_entry_rejects_wrong_sense_id_variant() {
    let errors = UnvalidatedWord::valid_default()
        .with_senses([
            UnvalidatedWordSense::valid_default().with_id("00000000-0000-4000-0000-000000000000")
        ])
        .into_vocabulary()
        .validate()
        .expect_err("Wrong variant UUID sense id must be rejected");

    assert_error(errors, ValidationError::InvalidUuidV4);
}

#[test]
fn validate_entry_rejects_nil_sense_id() {
    let errors = UnvalidatedWord::valid_default()
        .with_senses([
            UnvalidatedWordSense::valid_default().with_id("00000000-0000-0000-0000-000000000000")
        ])
        .into_vocabulary()
        .validate()
        .expect_err("Nil UUID sense id must be rejected");

    assert_error(errors, ValidationError::InvalidUuidV4);
}

#[test]
fn validate_entry_rejects_empty_term() {
    let errors = UnvalidatedWord::valid_default()
        .with_term("")
        .into_vocabulary()
        .validate()
        .expect_err("Empty term must be rejected");

    assert_error(
        errors,
        ValidationError::InvalidText {
            field: TextField::Term,
            violation: TextViolation::Empty,
        },
    );
}

#[test]
fn validate_entry_rejects_leading_term_whitespace() {
    let errors = UnvalidatedWord::valid_default()
        .with_term(" light")
        .into_vocabulary()
        .validate()
        .expect_err("Leading term whitespace must be rejected");

    assert_error(
        errors,
        ValidationError::InvalidText {
            field: TextField::Term,
            violation: TextViolation::Untrimmed,
        },
    );
}

#[test]
fn validate_entry_rejects_trailing_term_whitespace() {
    let errors = UnvalidatedWord::valid_default()
        .with_term(" light")
        .into_vocabulary()
        .validate()
        .expect_err("Trailing term whitespace must be rejected");

    assert_error(
        errors,
        ValidationError::InvalidText {
            field: TextField::Term,
            violation: TextViolation::Untrimmed,
        },
    );
}

#[test]
fn validate_entry_rejects_empty_pronunciation() {
    let errors = UnvalidatedWord::valid_default()
        .with_pronunciation("")
        .into_vocabulary()
        .validate()
        .expect_err("Empty pronunciation must be rejected");

    assert_error(
        errors,
        ValidationError::InvalidText {
            field: TextField::Pronunciation,
            violation: TextViolation::Empty,
        },
    );
}

#[test]
fn validate_entry_rejects_whitespace_only_pronunciation() {
    let errors = UnvalidatedWord::valid_default()
        .with_pronunciation(" \t")
        .into_vocabulary()
        .validate()
        .expect_err("Whitespace only pronunciation must be rejected");

    assert_error(
        errors,
        ValidationError::InvalidText {
            field: TextField::Pronunciation,
            violation: TextViolation::Empty,
        },
    );
}

#[test]
fn validate_entry_rejects_leading_pronunciation_whitespace() {
    let errors = UnvalidatedWord::valid_default()
        .with_pronunciation(" /laɪt/")
        .into_vocabulary()
        .validate()
        .expect_err("Leading pronunciation whitespace must be rejected");

    assert_error(
        errors,
        ValidationError::InvalidText {
            field: TextField::Pronunciation,
            violation: TextViolation::Untrimmed,
        },
    );
}

#[test]
fn validate_entry_rejects_trailing_pronunciation_whitespace() {
    let errors = UnvalidatedWord::valid_default()
        .with_pronunciation("/laɪt/ ")
        .into_vocabulary()
        .validate()
        .expect_err("Trailing pronunciation whitespace must be rejected");

    assert_error(
        errors,
        ValidationError::InvalidText {
            field: TextField::Pronunciation,
            violation: TextViolation::Untrimmed,
        },
    );
}

#[test]
fn validate_entry_rejects_empty_senses() {
    let errors = UnvalidatedWord::valid_default()
        .with_senses([])
        .into_vocabulary()
        .validate()
        .expect_err("Empty senses must be rejected");

    assert_error(errors, ValidationError::EmptySenses);
}

#[test]
fn validate_sense_accepts_verb() {
    let vocabulary = UnvalidatedWord::valid_default()
        .with_senses([UnvalidatedWordSense::valid_default().with_pos("verb")])
        .into_vocabulary()
        .validate()
        .unwrap();

    assert_eq!(
        vocabulary.notes()[0].sense_views().next().unwrap().pos,
        Pos::Verb
    );
}

#[test]
fn validate_sense_accepts_adverb() {
    let vocabulary = UnvalidatedWord::valid_default()
        .with_senses([UnvalidatedWordSense::valid_default().with_pos("adverb")])
        .into_vocabulary()
        .validate()
        .unwrap();

    assert_eq!(
        vocabulary.notes()[0].sense_views().next().unwrap().pos,
        Pos::Adverb
    );
}

#[test]
fn validate_entry_rejects_unknown_pos() {
    let errors = UnvalidatedWord::valid_default()
        .with_senses([UnvalidatedWordSense::valid_default().with_pos("nonn")])
        .into_vocabulary()
        .validate()
        .expect_err("Unknown part of speech must be rejected");

    assert_error(errors, ValidationError::InvalidPos);
}

#[test]
fn validate_entry_rejects_untrimmed_pos() {
    let errors = UnvalidatedWord::valid_default()
        .with_senses([UnvalidatedWordSense::valid_default().with_pos("noun ")])
        .into_vocabulary()
        .validate()
        .expect_err("Part of speech with trailing whitespace must be rejected");

    assert_error(
        errors,
        ValidationError::InvalidText {
            field: TextField::Pos,
            violation: TextViolation::Untrimmed,
        },
    );
}

#[test]
fn validate_entry_rejects_empty_definition() {
    let errors = UnvalidatedWord::valid_default()
        .with_senses([UnvalidatedWordSense::valid_default().with_definition("")])
        .into_vocabulary()
        .validate()
        .expect_err("Empty definition must be rejected");

    assert_error(
        errors,
        ValidationError::InvalidText {
            field: TextField::Definition,
            violation: TextViolation::Empty,
        },
    );
}

#[test]
fn validate_entry_rejects_leading_definition_whitespace() {
    let errors = UnvalidatedWord::valid_default()
        .with_senses([UnvalidatedWordSense::valid_default().with_definition(" definition")])
        .into_vocabulary()
        .validate()
        .expect_err("Leading whitespace definition must be rejected");

    assert_error(
        errors,
        ValidationError::InvalidText {
            field: TextField::Definition,
            violation: TextViolation::Untrimmed,
        },
    );
}

#[test]
fn validate_entry_rejects_trailing_definition_whitespace() {
    let errors = UnvalidatedWord::valid_default()
        .with_senses([UnvalidatedWordSense::valid_default().with_definition("definition ")])
        .into_vocabulary()
        .validate()
        .expect_err("Trailing whitespace definition must be rejected");

    assert_error(
        errors,
        ValidationError::InvalidText {
            field: TextField::Definition,
            violation: TextViolation::Untrimmed,
        },
    );
}

#[test]
fn validate_entry_rejects_empty_second_definition() {
    let errors = UnvalidatedWord::valid_default()
        .with_senses([
            UnvalidatedWordSense::valid_default(),
            UnvalidatedWordSense::valid_default()
                .with_id("10000000-0000-4000-8000-000000000003")
                .with_definition(""),
        ])
        .into_vocabulary()
        .validate()
        .expect_err("Empty definition must be rejected");

    assert_error(
        errors,
        ValidationError::InvalidText {
            field: TextField::Definition,
            violation: TextViolation::Empty,
        },
    );
}

#[test]
fn validate_entry_rejects_empty_cue() {
    let errors = UnvalidatedWord::valid_default()
        .with_senses([UnvalidatedWordSense::valid_default().with_cue(Some(""))])
        .into_vocabulary()
        .validate()
        .expect_err("Empty present cue must be rejected");

    assert_error(
        errors,
        ValidationError::InvalidText {
            field: TextField::Cue,
            violation: TextViolation::Empty,
        },
    );
}

#[test]
fn validate_entry_rejects_whitespace_only_cue() {
    let errors = UnvalidatedWord::valid_default()
        .with_senses([UnvalidatedWordSense::valid_default().with_cue(Some(" "))])
        .into_vocabulary()
        .validate()
        .expect_err("Whitespace only cue must be rejected");

    assert_error(
        errors,
        ValidationError::InvalidText {
            field: TextField::Cue,
            violation: TextViolation::Empty,
        },
    );
}

#[test]
fn validate_entry_rejects_leading_cue_whitespace() {
    let errors = UnvalidatedWord::valid_default()
        .with_senses([UnvalidatedWordSense::valid_default().with_cue(Some(" cue"))])
        .into_vocabulary()
        .validate()
        .expect_err("Leading whitespace cue must be rejected");

    assert_error(
        errors,
        ValidationError::InvalidText {
            field: TextField::Cue,
            violation: TextViolation::Untrimmed,
        },
    );
}

#[test]
fn validate_entry_rejects_trailing_cue_whitespace() {
    let errors = UnvalidatedWord::valid_default()
        .with_senses([UnvalidatedWordSense::valid_default().with_cue(Some("cue "))])
        .into_vocabulary()
        .validate()
        .expect_err("Trailing whitespace cue must be rejected");

    assert_error(
        errors,
        ValidationError::InvalidText {
            field: TextField::Cue,
            violation: TextViolation::Untrimmed,
        },
    );
}

fn entry_with_ids(entry_id: &str, sense_id: &str) -> UnvalidatedWord {
    UnvalidatedWord::valid_default()
        .with_id(entry_id)
        .with_senses([UnvalidatedWordSense::valid_default().with_id(sense_id)])
}

#[test]
fn validate_accepts_ids_unique_within_each_kind() {
    let first = "10000000-0000-4000-8000-000000000001";
    let second = "10000000-0000-4000-8000-000000000002";
    let entries = [entry_with_ids(first, second), entry_with_ids(second, first)];

    UnvalidatedLexicon::from_entries(entries)
        .validate()
        .unwrap();
}

#[test]
fn validate_rejects_duplicate_entry_ids() {
    let entry_id = "10000000-0000-4000-8000-000000000001";
    let entries = [
        entry_with_ids(entry_id, "10000000-0000-4000-8000-000000000002"),
        entry_with_ids(entry_id, "10000000-0000-4000-8000-000000000003"),
    ];

    let errors = UnvalidatedLexicon::from_entries(entries)
        .validate()
        .unwrap_err();

    assert_error(
        errors,
        ValidationError::DuplicateEntryId {
            id: entry_id.into(),
        },
    );
}

#[test]
fn validate_rejects_duplicate_sense_ids_within_entry() {
    let sense_id = "10000000-0000-4000-8000-000000000002";
    let entry = UnvalidatedWord::valid_default().with_senses([
        UnvalidatedWordSense::valid_default().with_id(sense_id),
        UnvalidatedWordSense::valid_default().with_id(sense_id),
    ]);

    let errors = entry.into_vocabulary().validate().unwrap_err();

    assert_error(
        errors,
        ValidationError::DuplicateSenseId {
            id: sense_id.into(),
        },
    );
}
