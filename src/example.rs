use serde::Serialize;
use thiserror::Error;

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct ExampleText {
    parts: Vec<ExamplePart>,
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum ExamplePart {
    Text(String),
    Highlight(String),
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ExampleError {
    #[error("Text must contain at least one highlighted fragment")]
    MissingHighlight,
    #[error("Highlighted fragment cannot be empty")]
    EmptyHighlight,
    #[error("Highlight is missing its closing delimiter")]
    UnclosedHighlight,
    #[error("Highlights cannot be nested")]
    NestedHighlight,
    #[error("Closing highlight delimiter has no matching opening delimiter")]
    UnexpectedClose,
}

impl ExampleText {
    pub fn parse(input: &str) -> Result<Self, ExampleError> {
        let mut parts = Vec::new();
        let mut text_start = 0;
        let mut opening = None;

        let bytes = input.as_bytes();
        let mut i = 0;

        while i + 1 < bytes.len() {
            match &bytes[i..i + 2] {
                b"{{" => {
                    if opening.is_some() {
                        return Err(ExampleError::NestedHighlight);
                    }

                    if text_start < i {
                        parts.push(ExamplePart::Text(input[text_start..i].into()));
                    }

                    opening = Some(i);
                    i += 2;
                }

                b"}}" => {
                    let start = opening.take().ok_or(ExampleError::UnexpectedClose)?;

                    let content = &input[start + 2..i];

                    if content.trim().is_empty() {
                        return Err(ExampleError::EmptyHighlight);
                    }

                    parts.push(ExamplePart::Highlight(content.into()));

                    i += 2;
                    text_start = i;
                }

                _ => i += 1,
            }
        }

        if opening.is_some() {
            return Err(ExampleError::UnclosedHighlight);
        }

        if text_start < input.len() {
            parts.push(ExamplePart::Text(input[text_start..].into()));
        }

        if !parts
            .iter()
            .any(|part| matches!(part, ExamplePart::Highlight(_)))
        {
            return Err(ExampleError::MissingHighlight);
        }

        Ok(Self { parts })
    }

    pub fn parts(&self) -> &[ExamplePart] {
        &self.parts
    }

    pub fn to_markup(&self) -> String {
        let mut output = String::new();
        for part in &self.parts {
            match part {
                ExamplePart::Text(text) => output.push_str(text),
                ExamplePart::Highlight(text) => {
                    output.push_str("{{");
                    output.push_str(text);
                    output.push_str("}}");
                }
            }
        }
        output
    }
}

impl Serialize for ExampleText {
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
        assert!(ExampleText::parse("").is_err());
    }

    #[test]
    fn highlighted_text_rejects_whitespace_only_highlight() {
        assert_eq!(
            ExampleText::parse("before {{ \t   }} after"),
            Err(ExampleError::EmptyHighlight),
        );
    }

    #[test]
    fn highlighted_text_accepts_multiple_highlights() {
        let markup = "{{one}} two and {{three}}";
        let text = ExampleText::parse(markup).unwrap();

        assert_eq!(
            text.parts(),
            [
                ExamplePart::Highlight("one".into()),
                ExamplePart::Text(" two and ".into()),
                ExamplePart::Highlight("three".into()),
            ],
        );
        assert_eq!(text.to_markup(), markup);
    }
}
