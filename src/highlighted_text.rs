use serde::Serialize;

// TODO: crate HighlightedTextError to decrease coupling and
// remove dependency from validation crate
use crate::validation::ValidationError;

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct HighlightedText {
    parts: Vec<TextPart>,
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum TextPart {
    Text(String),
    Highlight(String),
}

impl HighlightedText {
    pub fn parse(input: &str) -> Result<Self, ValidationError> {
        let mut parts = Vec::new();
        let mut text_start = 0;
        let mut opening = None;

        let bytes = input.as_bytes();
        let mut i = 0;

        while i + 1 < bytes.len() {
            match &bytes[i..i + 2] {
                b"{{" => {
                    if opening.is_some() {
                        return Err(ValidationError::NestedHighlight);
                    }

                    if text_start < i {
                        parts.push(TextPart::Text(input[text_start..i].into()));
                    }

                    opening = Some(i);
                    i += 2;
                }

                b"}}" => {
                    let start = opening.take().ok_or(ValidationError::UnexpectedClose)?;

                    let content = &input[start + 2..i];

                    if content.trim().is_empty() {
                        return Err(ValidationError::EmptyHighlight);
                    }

                    parts.push(TextPart::Highlight(content.into()));

                    i += 2;
                    text_start = i;
                }

                _ => i += 1,
            }
        }

        if opening.is_some() {
            return Err(ValidationError::UnclosedHighlight);
        }

        if text_start < input.len() {
            parts.push(TextPart::Text(input[text_start..].into()));
        }

        if !parts
            .iter()
            .any(|part| matches!(part, TextPart::Highlight(_)))
        {
            return Err(ValidationError::MissingHighlight);
        }

        Ok(Self { parts })
    }

    pub fn parts(&self) -> &[TextPart] {
        &self.parts
    }

    pub fn to_markup(&self) -> String {
        let mut output = String::new();
        for part in &self.parts {
            match part {
                TextPart::Text(text) => output.push_str(text),
                TextPart::Highlight(text) => {
                    output.push_str("{{");
                    output.push_str(text);
                    output.push_str("}}");
                }
            }
        }
        output
    }
}

impl Serialize for HighlightedText {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_markup())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn highlighted_text_rejects_empty_input() {
        assert!(HighlightedText::parse("").is_err());
    }

    #[test]
    fn highlighted_text_rejects_whitespace_only_highlight() {
        assert_eq!(
            HighlightedText::parse("before {{ \t   }} after"),
            Err(ValidationError::EmptyHighlight),
        );
    }

    #[test]
    fn highlighted_text_accepts_multiple_highlights() {
        let markup = "{{one}} two and {{three}}";
        let text = HighlightedText::parse(markup).unwrap();

        assert_eq!(
            text.parts(),
            [
                TextPart::Highlight("one".into()),
                TextPart::Text(" two and ".into()),
                TextPart::Highlight("three".into()),
            ],
        );
        assert_eq!(text.to_markup(), markup);
    }
}
