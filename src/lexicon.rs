use crate::note::EntryId;
use crate::note::SenseId;
use crate::note::Word;
use crate::note::WordSenseView;

#[derive(Debug, Clone)]
pub struct Lexicon {
    notes: Vec<Word>,
}

impl IntoIterator for Lexicon {
    type Item = Word;
    type IntoIter = std::vec::IntoIter<Word>;

    fn into_iter(self) -> Self::IntoIter {
        self.notes.into_iter()
    }
}

impl<'a> IntoIterator for &'a Lexicon {
    type Item = &'a Word;
    type IntoIter = std::slice::Iter<'a, Word>;

    fn into_iter(self) -> Self::IntoIter {
        self.notes.iter()
    }
}

impl Lexicon {
    pub(crate) fn from_notes(notes: Vec<Word>) -> Self {
        Self { notes }
    }

    pub fn notes(&self) -> &[Word] {
        &self.notes
    }

    pub fn get_note(&self, id: EntryId) -> Option<&Word> {
        self.notes.iter().find(|entry| entry.id() == id)
    }

    pub fn get_sense(&self, id: SenseId) -> Option<WordSenseView<'_>> {
        self.notes
            .iter()
            .flat_map(Word::sense_views)
            .find(|sense| sense.id == id)
    }
}
