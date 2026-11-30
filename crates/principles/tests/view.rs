use knowledge_markdown::{Bank, read};
use knowledge_principles::{
    graph::{graph_data, graph_page},
    notion::notion_markdown,
    render::render,
};
use knowledge_render::rank::Ranking;
use serde_json::Value;
use std::{fs, path::Path};

fn fixture_dir() -> &'static Path {
    Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/principles"
    ))
}

fn fixture() -> Bank {
    read(fixture_dir()).expect("valid fixture")
}

fn node<'a>(data: &'a Value, id: &str) -> &'a Value {
    data["nodes"]
        .as_array()
        .expect("nodes")
        .iter()
        .find(|node| node["id"] == id)
        .expect("node in graph")
}

#[test]
fn graph_nodes_carry_type_book_tags_and_book_reference() {
    let bank = fixture();
    let data = graph_data(&bank, &Ranking::of(&bank));

    let root = node(&data, "overview");
    assert_eq!(root["type"], "Felsefe");
    assert_eq!(root["tags"], serde_json::json!(["clean-code"]));
    assert_eq!(
        root["source"],
        "Clean Code, 1. bölüm Temiz Kod (sayfa 1–15)"
    );
    assert_eq!(root["status"], "Taslak");
    assert_eq!(root["place"], 1);
}

#[test]
fn a_relation_target_nobody_wrote_is_an_unwritten_node() {
    let bank = fixture();
    let data = graph_data(&bank, &Ranking::of(&bank));

    let missing = node(&data, "small-steps");
    assert_eq!(missing["written"], false);
    assert_eq!(missing["type"], "Henüz yazılmamış");
    assert_eq!(node(&data, "tests")["written"], true);
}

#[test]
fn the_graph_page_has_the_bank_title_and_its_relation_types() {
    let bank = fixture();
    let page = graph_page(&bank, &Ranking::of(&bank));

    assert!(page.contains("<title>Okuma ilkeleri</title>"));
    assert!(page.contains(r#""type":"hizmet eder""#));
    assert!(!page.contains("__DATA__"));
}

#[test]
fn a_typed_page_opens_with_a_blue_callout_and_the_book_reference() {
    let bank = fixture();
    let page = notion_markdown(&bank, &Ranking::of(&bank), "names").expect("written page");

    assert!(page.contains(":::callout 📘 blue\n**Tür:** Tutum"));
    assert!(page.contains("**Kitapta:** Clean Code, 2. bölüm Anlamlı İsimler (sayfa 18)"));
    assert!(page.contains("[testlere](tests.html)"));
}

#[test]
fn a_page_lists_the_relations_pointing_at_it() {
    let bank = fixture();
    let page = notion_markdown(&bank, &Ranking::of(&bank), "overview").expect("written page");

    assert!(page.contains("## Gelen ilişkiler"));
    assert!(page.contains("- **hizmet eder:** [Adlar niyeti söyler](names.html)"));
}

/// The fixture is copied so the generated html/ never lands in the repository.
#[test]
fn a_bank_renders_its_pages_and_graph_into_html() {
    let bank_dir = tempfile::tempdir().expect("temp dir");
    for entry in fs::read_dir(fixture_dir()).expect("read fixture") {
        let entry = entry.expect("fixture entry");
        fs::copy(entry.path(), bank_dir.path().join(entry.file_name())).expect("copy file");
    }
    let bank = read(bank_dir.path()).expect("valid fixture");

    let summary = render(&bank, bank_dir.path()).expect("notion-page is installed");

    let html = bank_dir.path().join("html");
    assert!(html.join("names.html").is_file());
    assert!(html.join("graph.html").is_file());
    assert!(summary.starts_with("4 sayfa ve graf üretildi. En yüksek PageRank: Okunur kod"));
}
