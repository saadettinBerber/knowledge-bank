use knowledge_markdown::read;
use knowledge_software_concerns::render::render;
use std::{fs, path::Path};

/// The fixture is copied so the generated html/ never lands in the repository.
fn copy(from: &Path, to: &Path) {
    fs::create_dir_all(to).expect("create folder");
    for entry in fs::read_dir(from).expect("read fixture") {
        let entry = entry.expect("fixture entry");
        let target = to.join(entry.file_name());
        if entry.file_type().expect("file type").is_dir() {
            copy(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).expect("copy file");
        }
    }
}

#[test]
fn a_bank_renders_its_pages_and_graph_into_html() {
    let bank_dir = tempfile::tempdir().expect("temp dir");
    copy(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/concerns"),
        bank_dir.path(),
    );
    let bank = read(bank_dir.path()).expect("valid fixture");

    let summary = render(&bank, bank_dir.path()).expect("notion-page is installed");

    let html = bank_dir.path().join("html");
    assert!(html.join("index.html").is_file());
    assert!(html.join("weather/report/rounding.html").is_file());
    let graph = fs::read_to_string(html.join("graph.html")).expect("graph page written");
    assert!(graph.contains("weather/collection/overview"));
    assert!(
        summary.starts_with("5 sayfa ve graf üretildi. En yüksek PageRank: Veri toplama (0.294)")
    );
}
