use serde::Serialize;

use crate::lexicon::Lexicon;
use crate::note::EntryId;
use crate::web::templates::HtmlTemplate;
use crate::web::templates::template;

#[derive(Serialize)]
pub struct LexiconIndex<'a> {
    entries: Vec<VocabularyIndexRow<'a>>,
}

#[derive(Serialize)]
struct VocabularyIndexRow<'a> {
    id: EntryId,
    term: &'a str,
}

impl HtmlTemplate for LexiconIndex<'_> {
    const TEMPLATE: &'static str = "vocabulary-index.html";
    const SOURCE: &'static str = template!("vocabulary-index.html");
}

impl<'a> From<&'a Lexicon> for LexiconIndex<'a> {
    fn from(vocabulary: &'a Lexicon) -> Self {
        let mut entries: Vec<_> = vocabulary
            .notes()
            .iter()
            .map(|entry| VocabularyIndexRow {
                id: entry.id(),
                term: entry.term(),
            })
            .collect();
        entries.sort_by_cached_key(|entry| entry.term.to_lowercase());

        Self { entries }
    }
}
