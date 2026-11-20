use std::io;

use crate::highlighted_text::HighlightedText;
use crate::highlighted_text::TextPart;
use crate::vocabulary::Entry;
use crate::vocabulary::Vocabulary;

fn render_text(text: &str) -> String {
    html_escape::encode_text(text)
        .replace("\r\n", "\n")
        .replace('\r', "\n")
        .replace('\n', "<br>")
}

fn render_example(example: &HighlightedText) -> String {
    let mut html = String::from("<div class=\"example\">");

    for part in example.parts() {
        match part {
            TextPart::Text(text) => {
                html.push_str(&render_text(text));
            }
            TextPart::Highlight(text) => {
                html.push_str("<b>");
                html.push_str(&render_text(text));
                html.push_str("</b>");
            }
        }
    }

    html.push_str("</div>");
    html
}

pub fn export_tsv(vocabulary: &Vocabulary) -> Result<String, csv::Error> {
    let mut writer = csv::WriterBuilder::new()
        .delimiter(b'\t')
        .from_writer(Vec::new());

    for s in vocabulary.into_iter().flat_map(Entry::sense_views) {
        let examples = s.examples.iter().map(render_example).collect::<String>();

        writer.write_record([
            s.id.to_string(),
            render_text(s.term),
            render_text(s.pronunciation),
            s.pos.to_string(),
            render_text(s.definition),
            examples,
        ])?;
    }

    let result = writer.into_inner().map_err(|error| error.into_error())?;

    String::from_utf8(result)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error).into())
}
