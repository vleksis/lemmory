use uuid::Uuid;

use super::collect::collect_all;
use super::error::Errors;
use super::error::TextField;
use super::error::TextViolation;
use super::error::ValidationError;
use crate::ExampleText;
use crate::note::EntryId;
use crate::note::Pos;
use crate::note::Schema;
use crate::note::SenseId;
use crate::source::Located;

fn validate_text(value: &str) -> Option<TextViolation> {
    let trimmed = value.trim();

    if trimmed.is_empty() {
        return Some(TextViolation::Empty);
    }

    if trimmed != value {
        return Some(TextViolation::Untrimmed);
    }

    None
}

fn check_text(field: TextField, value: &str) -> Result<(), ValidationError> {
    if let Some(violation) = validate_text(value) {
        return Err(ValidationError::InvalidText { field, violation });
    }
    Ok(())
}

pub trait UnvalidatedField {
    type Validated;

    fn validate(self) -> Result<Self::Validated, ValidationError>;
}

impl<T: UnvalidatedField> Located<T> {
    pub fn validate(self) -> Result<Located<T::Validated>, Errors> {
        self.try_map(T::validate).map_err(Errors::one)
    }
}

#[derive(Debug)]
pub struct UnvalidatedEntryId(pub String);

impl UnvalidatedField for UnvalidatedEntryId {
    type Validated = EntryId;

    fn validate(self) -> Result<Self::Validated, ValidationError> {
        check_text(TextField::EntryId, &self.0)?;
        validate_uuid(self.0)
    }
}

#[derive(Debug)]
pub struct UnvalidatedSenseId(pub String);

impl UnvalidatedField for UnvalidatedSenseId {
    type Validated = SenseId;

    fn validate(self) -> Result<Self::Validated, ValidationError> {
        check_text(TextField::SenseId, &self.0)?;
        validate_uuid(self.0)
    }
}

#[derive(Debug)]
pub struct UnvalidatedPos(pub String);

impl UnvalidatedField for UnvalidatedPos {
    type Validated = Pos;

    fn validate(self) -> Result<Self::Validated, ValidationError> {
        check_text(TextField::Pos, &self.0)?;
        self.0.parse().map_err(|_| ValidationError::InvalidPos)
    }
}

#[derive(Debug)]
pub struct UnvalidatedTerm(pub String);

impl UnvalidatedField for UnvalidatedTerm {
    type Validated = String;

    fn validate(self) -> Result<Self::Validated, ValidationError> {
        check_text(TextField::Term, &self.0)?;
        Ok(self.0)
    }
}

#[derive(Debug)]
pub struct UnvalidatedPronunciation(pub String);

impl UnvalidatedField for UnvalidatedPronunciation {
    type Validated = String;

    fn validate(self) -> Result<Self::Validated, ValidationError> {
        check_text(TextField::Pronunciation, &self.0)?;
        Ok(self.0)
    }
}

#[derive(Debug)]
pub struct UnvalidatedDefinition(pub String);

impl UnvalidatedField for UnvalidatedDefinition {
    type Validated = String;

    fn validate(self) -> Result<Self::Validated, ValidationError> {
        check_text(TextField::Definition, &self.0)?;
        Ok(self.0)
    }
}

#[derive(Debug)]
pub struct UnvalidatedCue(pub String);

impl UnvalidatedField for UnvalidatedCue {
    type Validated = String;

    fn validate(self) -> Result<Self::Validated, ValidationError> {
        check_text(TextField::Cue, &self.0)?;
        Ok(self.0)
    }
}

#[derive(Debug)]
pub struct UnvalidatedExample(pub String);

impl UnvalidatedField for UnvalidatedExample {
    type Validated = ExampleText;

    fn validate(self) -> Result<Self::Validated, ValidationError> {
        check_text(TextField::Example, &self.0)?;
        ExampleText::parse(&self.0).map_err(Into::into)
    }
}

pub fn validate_examples(
    raw: Located<Vec<Located<String>>>,
) -> Result<Vec<Located<ExampleText>>, Errors> {
    if raw.as_inner().is_empty() {
        return Err(Errors::one(raw.with_value(ValidationError::EmptyExamples)));
    }

    collect_all(
        raw.into_inner()
            .into_iter()
            .map(|e| e.map(UnvalidatedExample).validate()),
    )
}

#[derive(Debug)]
pub struct UnvalidatedSchema(pub String);

impl UnvalidatedField for UnvalidatedSchema {
    type Validated = Schema;

    fn validate(self) -> Result<Self::Validated, ValidationError> {
        check_text(TextField::Schema, &self.0)?;
        self.0
            .parse()
            .map_err(|_| ValidationError::UnsupportedSchema)
    }
}

fn validate_uuid<T: From<Uuid>>(raw: String) -> Result<T, ValidationError> {
    let id = Uuid::try_parse(&raw).map_err(|_| ValidationError::InvalidUuidV4)?;

    if id.get_version() != Some(uuid::Version::Random) || id.get_variant() != uuid::Variant::RFC4122
    {
        return Err(ValidationError::InvalidUuidV4);
    }

    if raw != id.to_string() {
        return Err(ValidationError::NonCanonicalUuid { expected: id });
    }

    Ok(id.into())
}
