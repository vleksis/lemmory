use serde::Serialize;

use crate::vocabulary::EntryId;
use crate::vocabulary::Vocabulary;
use crate::web::templates::HtmlTemplate;
use crate::web::templates::template;

#[derive(Serialize)]
pub struct VocabularyIndex<'a> {
    entries: Vec<VocabularyIndexRow<'a>>,
}

#[derive(Serialize)]
struct VocabularyIndexRow<'a> {
    id: EntryId,
    term: &'a str,
}

impl HtmlTemplate for VocabularyIndex<'_> {
    const TEMPLATE: &'static str = "vocabulary-index.html";
    const SOURCE: &'static str = template!("vocabulary-index.html");
}

impl<'a> From<&'a Vocabulary> for VocabularyIndex<'a> {
    fn from(vocabulary: &'a Vocabulary) -> Self {
        let mut entries: Vec<_> = vocabulary
            .entries()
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
