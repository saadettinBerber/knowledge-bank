//! Which view `kb render` draws a bank with: `x-view` in the bank's `index.md`.
use knowledge_markdown::Bank;
use std::{error::Error, fmt};

const VIEW_KEY: &str = "x-view";

#[derive(Debug, PartialEq, Eq)]
pub enum View {
    SoftwareConcerns,
    Principles,
}

/// `x-view` names a view this `kb` does not have.
#[derive(Debug, PartialEq, Eq)]
pub struct UnknownView(pub String);

impl fmt::Display for UnknownView {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "index.md has x-view {}; known views are software-concerns and principles",
            self.0
        )
    }
}

impl Error for UnknownView {}

/// A bank without `x-view` is drawn as software concerns, as every bank was before views existed.
pub fn view_of(bank: &Bank) -> Result<View, UnknownView> {
    let Some(named) = bank
        .pages
        .get("index")
        .and_then(|index| index.front.get(VIEW_KEY))
    else {
        return Ok(View::SoftwareConcerns);
    };
    match named.as_str() {
        Some("software-concerns") => Ok(View::SoftwareConcerns),
        Some("principles") => Ok(View::Principles),
        _ => Err(UnknownView(
            serde_json::to_string(named).unwrap_or_default(),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, path::Path};

    fn bank_with_index(index: &str) -> Bank {
        let dir = tempfile::tempdir().expect("temp dir");
        fs::write(dir.path().join("index.md"), index).expect("write index");
        knowledge_markdown::read(dir.path()).expect("valid bank")
    }

    #[test]
    fn a_bank_without_x_view_is_drawn_as_software_concerns() {
        let concerns = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../software-concerns/tests/fixtures/concerns");
        let bank = knowledge_markdown::read(&concerns).expect("valid fixture");
        assert_eq!(view_of(&bank), Ok(View::SoftwareConcerns));
    }

    #[test]
    fn x_view_picks_the_view() {
        let bank = bank_with_index("---\ntitle: İlkeler\nx-view: principles\n---\n");
        assert_eq!(view_of(&bank), Ok(View::Principles));
    }

    #[test]
    fn an_unknown_view_is_an_error_not_a_fallback() {
        let bank = bank_with_index("---\nx-view: recipes\n---\n");
        assert_eq!(view_of(&bank), Err(UnknownView("\"recipes\"".into())));
    }
}
