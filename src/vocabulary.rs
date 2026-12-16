use crate::note::EntryId;
use crate::note::SenseId;
use crate::note::Word;
use crate::note::WordSenseView;

#[derive(Debug, Clone)]
pub struct Vocabulary {
    entries: Vec<Word>,
}

impl IntoIterator for Vocabulary {
    type Item = Word;
    type IntoIter = std::vec::IntoIter<Word>;

    fn into_iter(self) -> Self::IntoIter {
        self.entries.into_iter()
    }
}

impl<'a> IntoIterator for &'a Vocabulary {
    type Item = &'a Word;
    type IntoIter = std::slice::Iter<'a, Word>;

    fn into_iter(self) -> Self::IntoIter {
        self.entries.iter()
    }
}

impl Vocabulary {
    pub(crate) fn from_entries(entries: Vec<Word>) -> Self {
        Self { entries }
    }

    pub fn entries(&self) -> &[Word] {
        &self.entries
    }

    pub fn get_entry(&self, id: EntryId) -> Option<&Word> {
        self.entries.iter().find(|entry| entry.id() == id)
    }

    pub fn get_sense(&self, id: SenseId) -> Option<WordSenseView<'_>> {
        self.entries
            .iter()
            .flat_map(Word::sense_views)
            .find(|sense| sense.id == id)
    }
}
