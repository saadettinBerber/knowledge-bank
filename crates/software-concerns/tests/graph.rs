use knowledge_markdown::read;
use knowledge_render::rank::Ranking;
use knowledge_software_concerns::graph::{graph_data, graph_page};
use serde_json::Value;
use std::path::Path;

const REPORT: &str = "weather/report/overview";
const ROUNDING: &str = "weather/report/rounding";
const COLLECTION: &str = "weather/collection/overview";

fn fixture() -> knowledge_markdown::Bank {
    read(&Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/concerns"))
        .expect("valid fixture")
}

fn node<'a>(data: &'a Value, id: &str) -> &'a Value {
    data["nodes"]
        .as_array()
        .and_then(|nodes| nodes.iter().find(|n| n["id"] == id))
        .expect("node listed")
}

#[test]
fn graph_data_lists_written_and_unwritten_nodes_with_their_labels() {
    let bank = fixture();
    let data = graph_data(&bank, &Ranking::of(&bank));

    let report = node(&data, REPORT);
    assert_eq!(report["typeTr"], "Kaygı");
    assert_eq!(report["status"], "Kararlı");
    assert_eq!(report["trust"], "İnsan onaylı");
    assert_eq!(report["parent"], "weather/overview");
    assert_eq!(
        report["place"], 2,
        "ties with the collection node, which sorts first by id"
    );

    let collection = node(&data, COLLECTION);
    assert_eq!(collection["label"], "Veri toplama");
    assert_eq!(collection["type"], "Missing");
    assert_eq!(collection["page"], "");
    assert_eq!(collection["parent"], "weather/overview");

    let rounding_edges: Vec<&Value> = data["edges"]
        .as_array()
        .expect("edges listed")
        .iter()
        .filter(|edge| edge["source"] == ROUNDING)
        .collect();
    assert_eq!(rounding_edges.len(), 3, "two relations and one tree edge");
    assert_eq!(
        rounding_edges[0]["reason"],
        "Rapor için <code>rawValue</code> alanı eklenecek."
    );
}

#[test]
fn the_graph_page_carries_the_data_and_escapes_closing_tags() {
    let bank = fixture();
    let page = graph_page(&bank, &Ranking::of(&bank));
    assert!(!page.contains("__DATA__"));
    assert!(
        page.contains("<title>Örnek kaygılar</title>"),
        "the title comes from index.md"
    );
    assert!(page.contains(r#"const DATA = {"edges":"#));
    assert!(
        !page.contains("</td>"),
        "panel HTML must not close the script tag"
    );
}
