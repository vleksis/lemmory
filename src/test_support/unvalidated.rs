#![expect(
    dead_code,
    reason = "The builder setters are being added before their test callers."
)]

use crate::note::Pos;
use crate::note::Schema;
use crate::source::Located;
use crate::unvalidated::UnvalidatedLexicon;
use crate::unvalidated::UnvalidatedWord;
use crate::unvalidated::UnvalidatedWordSense;

#[derive(Debug, PartialEq, Eq)]
pub struct UnvalidatedEntryValues<'a> {
    pub schema: &'a str,
    pub id: &'a str,
    pub term: &'a str,
    pub pronunciation: &'a str,
    pub senses: Vec<UnvalidatedSenseValues<'a>>,
}

impl<'a> UnvalidatedEntryValues<'a> {
    pub fn build_no_span(self) -> UnvalidatedWord {
        UnvalidatedWord {
            schema: Located::no_span(self.schema),
            id: Located::no_span(self.id),
            term: Located::no_span(self.term),
            pronunciation: Located::no_span(self.pronunciation),
            senses: Located::no_span(
                self.senses
                    .into_iter()
                    .map(UnvalidatedSenseValues::build_no_span)
                    .collect::<Vec<_>>(),
            ),
        }
    }

    pub fn valid_default() -> UnvalidatedEntryValues<'static> {
        UnvalidatedEntryValues::<'static> {
            schema: Schema::V1.into(),
            id: "00000000-0000-4000-8000-000000000001",
            term: "light",
            pronunciation: "/laɪt/",
            senses: vec![UnvalidatedSenseValues::valid_default()],
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct UnvalidatedSenseValues<'a> {
    pub id: &'a str,
    pub pos: &'a str,
    pub definition: &'a str,
    pub cue: Option<&'a str>,
    pub examples: Vec<&'a str>,
}

impl<'a> UnvalidatedSenseValues<'a> {
    pub fn build_no_span(self) -> UnvalidatedWordSense {
        UnvalidatedWordSense {
            id: Located::no_span(self.id),
            pos: Located::no_span(self.pos),
            definition: Located::no_span(self.definition),
            cue: self.cue.map(Located::no_span),
            examples: Located::no_span(
                self.examples
                    .into_iter()
                    .map(Located::no_span)
                    .collect::<Vec<_>>(),
            ),
        }
    }

    pub fn valid_default() -> UnvalidatedSenseValues<'static> {
        UnvalidatedSenseValues::<'static> {
            id: "00000000-0000-4000-8000-000000000002",
            pos: Pos::Noun.into(),
            definition: "Something that makes things visible.",
            cue: None,
            examples: vec!["Turn on the {{light}}."],
        }
    }
}

impl UnvalidatedLexicon {
    pub(crate) fn from_entries(entries: impl Into<Vec<UnvalidatedWord>>) -> Self {
        Self {
            entries: entries.into(),
        }
    }
}

impl UnvalidatedWord {
    pub fn into_vocabulary(self) -> UnvalidatedLexicon {
        UnvalidatedLexicon::from_entries([self])
    }

    pub fn values<'a>(&'a self) -> UnvalidatedEntryValues<'a> {
        UnvalidatedEntryValues {
            schema: self.schema.as_inner(),
            id: self.id.as_inner(),
            term: self.term.as_inner(),
            pronunciation: self.pronunciation.as_inner(),
            senses: self
                .senses
                .as_inner()
                .iter()
                .map(UnvalidatedWordSense::values)
                .collect(),
        }
    }

    pub fn valid_default() -> Self {
        UnvalidatedEntryValues::valid_default().build_no_span()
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

    pub fn with_senses(mut self, senses: impl Into<Vec<UnvalidatedWordSense>>) -> Self {
        self.senses.value = senses.into();
        self
    }
}

impl UnvalidatedWordSense {
    pub fn values<'a>(&'a self) -> UnvalidatedSenseValues<'a> {
        UnvalidatedSenseValues {
            id: self.id.as_inner(),
            pos: self.pos.as_inner(),
            definition: self.definition.as_inner(),
            cue: self.cue.as_ref().map(Located::as_inner).map(String::as_str),
            examples: self
                .examples
                .as_inner()
                .iter()
                .map(Located::as_inner)
                .map(String::as_str)
                .collect(),
        }
    }

    pub fn valid_default() -> Self {
        UnvalidatedSenseValues::valid_default().build_no_span()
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
