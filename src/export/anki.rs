use std::fmt::Write;

use crate::highlighted_text::HighlightedText;
use crate::highlighted_text::TextPart;
use crate::vocabulary::Entry;
use crate::vocabulary::Vocabulary;

fn render_example(example: &HighlightedText) -> String {
    let mut html = String::new();

    for part in example.parts() {
        match part {
            TextPart::Text(text) => {
                html.push_str(&html_escape::encode_text(text));
            }
            TextPart::Highlight(text) => {
                write!(html, "<b>{}</b>", html_escape::encode_text(text)).unwrap();
            }
        }
    }

    html
}

pub fn export_tsv(vocabulary: &Vocabulary) -> String {
    let mut result = String::new();

    for s in vocabulary.into_iter().flat_map(Entry::sense_views) {
        let examples = s
            .examples
            .iter()
            .map(render_example)
            .collect::<Vec<_>>()
            .join("<br>");

        writeln!(
            result,
            "{}\t{}\t{}\t{}\t{}\t{}",
            s.id, s.term, s.pronunciation, s.pos, s.definition, examples,
        )
        .unwrap();
    }

    result
}
