use knowledge_markdown::{ReadError, read};
use std::path::Path;

const BOOK: &str = "clean-code/overview";
const ERRORS: &str = "clean-code/error-handling";
const FUNCTIONS: &str = "clean-code/functions";
const NOTE: &str = "notes/null-handling";

fn fixture(name: &str) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

#[test]
fn a_bank_folder_becomes_a_graph_of_its_typed_pages() {
    let bank = read(&fixture("books")).expect("fixture is a valid bank");

    let ids: Vec<&str> = bank.pages.keys().map(String::as_str).collect();
    assert_eq!(ids, [ERRORS, BOOK, "index", NOTE]);
    assert!(bank.graph.node("index").is_none());

    let chapter = bank.graph.node(ERRORS).expect("typed page is a node");
    assert_eq!(chapter.kind, "Chapter");
    assert_eq!(chapter.title, "Error handling");
    assert_eq!(chapter.parent.as_deref(), Some(BOOK));

    let cited_by: Vec<&str> = bank
        .graph
        .incoming(ERRORS)
        .map(|r| r.from.as_str())
        .collect();
    assert_eq!(cited_by, [NOTE]);
    assert_eq!(bank.graph.missing(), [FUNCTIONS]);
    assert_eq!(bank.link_titles[FUNCTIONS], "Functions");
}

#[test]
fn a_page_with_unclosed_front_matter_is_reported_with_its_path() {
    let error = read(&fixture("broken")).expect_err("front matter is not closed");
    assert!(matches!(&error, ReadError::FrontMatter { path, .. } if path.ends_with("page.md")));
}
