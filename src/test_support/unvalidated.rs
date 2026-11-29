#![expect(
    dead_code,
    reason = "The builder setters are being added before their test callers."
)]

use crate::Located;
use crate::unvalidated::UnvalidatedEntry;
use crate::unvalidated::UnvalidatedSense;
use crate::vocabulary::Pos;
use crate::vocabulary::Schema;

impl UnvalidatedEntry {
    pub fn valid_default() -> Self {
        Self {
            schema: Located::no_span(Schema::V1.to_string()),
            id: Located::no_span("00000000-0000-4000-8000-000000000001".to_owned()),
            term: Located::no_span("light".to_owned()),
            pronunciation: Located::no_span("/laɪt/".to_owned()),
            senses: Located::no_span(vec![UnvalidatedSense::valid_default()]),
        }
    }

    pub fn with_schema(mut self, schema: impl Into<String>) -> Self {
        self.schema.value = schema.into();
        self
    }

    pub fn with_id(mut self, id: impl Into<String>) -> Self {
        self.id.value = id.into();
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
            id: Located::no_span("00000000-0000-4000-8000-000000000002".to_owned()),
            pos: Located::no_span(Pos::Noun.to_string()),
            definition: Located::no_span("Something that makes things visible.".to_owned()),
            cue: None,
            examples: Located::no_span(vec![Located::no_span("Turn on the {{light}}.".to_owned())]),
        }
    }

    pub fn with_id(mut self, id: impl Into<String>) -> Self {
        self.id.value = id.into();
        self
    }

    pub fn with_pos(mut self, pos: impl Into<String>) -> Self {
        self.pos.value = pos.into();
        self
    }

    pub fn with_definition(mut self, definition: impl Into<String>) -> Self {
        self.definition.value = definition.into();
        self
    }

    pub fn with_cue(mut self, cue: Option<&str>) -> Self {
        self.cue = cue.map(str::to_string).map(Located::no_span);
        self
    }

    pub fn with_examples(mut self, examples: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.examples.value = examples
            .into_iter()
            .map(Into::into)
            .map(Located::no_span)
            .collect();
        self
    }
}
