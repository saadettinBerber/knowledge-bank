//! Reads a bank kept as Markdown files with YAML front matter (OKF) into the core graph.

mod bank;
mod relations;
mod trust;

pub use bank::{Bank, Page, ReadError, read};
pub use relations::{ParsedRelation, relations, replace_node_links};
pub use serde_yaml_ng::Mapping;
use serde_yaml_ng::Value;
use std::{error::Error, fmt};
pub use trust::{Trust, trust};

const FENCE: &str = "---";

#[derive(Debug, PartialEq)]
pub enum FrontMatterError {
    Unclosed,
    Invalid(String),
}

impl fmt::Display for FrontMatterError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unclosed => formatter.write_str("front matter has no closing ---"),
            Self::Invalid(reason) => {
                write!(formatter, "front matter is not a YAML mapping: {reason}")
            }
        }
    }
}

impl Error for FrontMatterError {}

/// A text without a leading `---` line has no front matter and is all body.
///
/// Lines may end in `\n` or `\r\n`, as Git checks Markdown out on Windows.
pub fn split_front_matter(text: &str) -> Result<(Mapping, &str), FrontMatterError> {
    let Some(rest) = after_fence(text) else {
        return Ok((Mapping::new(), text));
    };
    let (head, body) = at_closing_fence(rest).ok_or(FrontMatterError::Unclosed)?;
    let value: Value = serde_yaml_ng::from_str(head)
        .map_err(|error| FrontMatterError::Invalid(error.to_string()))?;
    match value {
        Value::Null => Ok((Mapping::new(), body)),
        Value::Mapping(mapping) => Ok((mapping, body)),
        _ => Err(FrontMatterError::Invalid(
            "expected key: value pairs".into(),
        )),
    }
}

/// The text after a leading `---` line, if it starts with one.
fn after_fence(text: &str) -> Option<&str> {
    let rest = text.strip_prefix(FENCE)?;
    rest.strip_prefix('\n').or_else(|| rest.strip_prefix("\r\n"))
}

/// The YAML before the first `---` line and the body after it.
fn at_closing_fence(rest: &str) -> Option<(&str, &str)> {
    let mut line = 0;
    loop {
        if let Some(body) = after_fence(&rest[line..]) {
            return Some((&rest[..line], body));
        }
        line += rest[line..].find('\n')? + 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(mapping: &Mapping, key: &str) -> Option<String> {
        mapping.get(key).and_then(Value::as_str).map(Into::into)
    }

    #[test]
    fn front_matter_is_split_from_body() {
        let (front, body) =
            split_front_matter("---\ntype: Chapter\ntitle: \"Errors\"\n---\n\n## Body\n")
                .expect("valid page");
        assert_eq!(text(&front, "type").as_deref(), Some("Chapter"));
        assert_eq!(text(&front, "title").as_deref(), Some("Errors"));
        assert_eq!(body, "\n## Body\n");
    }

    #[test]
    fn front_matter_with_windows_line_endings_is_split_from_body() {
        let (front, body) = split_front_matter(
            "---\r\ntype: Chapter\r\ntitle: \"Errors\"\r\n---\r\n\r\n## Body\r\n",
        )
        .expect("valid page");
        assert_eq!(text(&front, "type").as_deref(), Some("Chapter"));
        assert_eq!(text(&front, "title").as_deref(), Some("Errors"));
        assert_eq!(body, "\r\n## Body\r\n");
        let (front, body) = split_front_matter("---\r\n---\r\nbody").expect("valid page");
        assert!(front.is_empty());
        assert_eq!(body, "body");
    }

    #[test]
    fn a_page_without_front_matter_is_all_body() {
        let (front, body) = split_front_matter("# Index\n").expect("valid page");
        assert!(front.is_empty());
        assert_eq!(body, "# Index\n");
    }

    #[test]
    fn empty_front_matter_is_an_empty_mapping() {
        let (front, body) = split_front_matter("---\n---\nbody").expect("valid page");
        assert!(front.is_empty());
        assert_eq!(body, "body");
    }

    #[test]
    fn unclosed_front_matter_is_rejected() {
        assert_eq!(
            split_front_matter("---\ntype: Chapter\n"),
            Err(FrontMatterError::Unclosed)
        );
    }

    #[test]
    fn front_matter_that_is_not_a_mapping_is_rejected() {
        assert!(matches!(
            split_front_matter("---\n- a\n---\n"),
            Err(FrontMatterError::Invalid(_))
        ));
    }
}
