use knowledge_markdown::read;
use knowledge_render::rank::Ranking;
use knowledge_software_concerns::graph::graph_data;
use serde_json::Value;
use std::{fs, path::Path};

/// `concerns-python.json` is render.py's graph data for the fixture, made once with
/// `python3 render.py <copy of the fixture>`. HTML fields are left out: Python-Markdown and
/// CommonMark render some lists differently, and the panel only shows them.
#[test]
fn graph_data_matches_render_py() {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let bank = read(&fixtures.join("concerns")).expect("valid fixture");
    let mut rust = graph_data(&bank, &Ranking::of(&bank));
    for node in rust["nodes"].as_array_mut().expect("nodes listed") {
        node.as_object_mut().and_then(|node| node.remove("html"));
    }
    for edge in rust["edges"].as_array_mut().expect("edges listed") {
        edge.as_object_mut().and_then(|edge| edge.remove("reason"));
    }
    let python: Value = serde_json::from_str(
        &fs::read_to_string(fixtures.join("concerns-python.json")).expect("expected data"),
    )
    .expect("valid JSON");
    assert_eq!(rust, python);
}
