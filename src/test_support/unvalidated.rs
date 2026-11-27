#![expect(
    dead_code,
    reason = "The builder setters are being added before their test callers."
)]

use uuid::uuid;

use crate::unvalidated::Located;
use crate::unvalidated::UnvalidatedEntry;
use crate::unvalidated::UnvalidatedSense;
use crate::vocabulary::EntryId;
use crate::vocabulary::Pos;
use crate::vocabulary::Schema;
use crate::vocabulary::SenseId;

fn located<T>(value: T) -> Located<T> {
    Located { value, span: None }
}

impl UnvalidatedEntry {
    pub fn valid_default() -> Self {
        Self {
            schema: located(Schema::v1()),
            id: located(uuid!("00000000-0000-4000-8000-000000000001").into()),
            term: located("light".to_owned()),
            pronunciation: located("/laɪt/".to_owned()),
            senses: located(vec![UnvalidatedSense::valid_default()]),
        }
    }

    pub fn with_schema(mut self, schema: Schema) -> Self {
        self.schema.value = schema;
        self
    }

    pub fn with_id(mut self, id: EntryId) -> Self {
        self.id.value = id;
        self
    }

    pub fn with_term(mut self, term: impl Into<String>) -> Self {
        self.term.value = term.into();
        self
    }

    pub fn with_pronunciation(mut self, pronunciation: impl Into<String>) -> Self {
        self.pronunciation.value = pronunciation.into();
        self
    }

    pub fn with_senses(mut self, senses: impl Into<Vec<UnvalidatedSense>>) -> Self {
        self.senses.value = senses.into();
        self
    }
}

impl UnvalidatedSense {
    pub fn valid_default() -> Self {
        Self {
            id: located(uuid!("00000000-0000-4000-8000-000000000002").into()),
            pos: located(Pos::Noun),
            definition: located("Something that makes things visible.".to_owned()),
            cue: None,
            examples: located(vec![located("Turn on the {{light}}.".to_owned())]),
        }
    }

    pub fn with_id(mut self, id: SenseId) -> Self {
        self.id.value = id;
        self
    }

    pub fn with_pos(mut self, pos: Pos) -> Self {
        self.pos.value = pos;
        self
    }

    pub fn with_definition(mut self, definition: impl Into<String>) -> Self {
        self.definition.value = definition.into();
        self
    }

    pub fn with_cue(mut self, cue: Option<&str>) -> Self {
        self.cue = cue.map(str::to_string).map(located);
        self
    }

    pub fn with_examples(mut self, examples: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.examples.value = examples.into_iter().map(Into::into).map(located).collect();
        self
    }
}
