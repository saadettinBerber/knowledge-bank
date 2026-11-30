use knowledge_markdown::{Bank, read};
use knowledge_render::rank::Ranking;
use knowledge_software_concerns::notion::notion_markdown;
use std::path::Path;

fn fixture() -> Bank {
    read(&Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/concerns"))
        .expect("valid fixture")
}

fn page(bank: &Bank, id: &str) -> String {
    notion_markdown(bank, &Ranking::of(bank), id).expect("page exists")
}

#[test]
fn a_decision_page_links_its_parent_and_its_place_in_the_graph() {
    let bank = fixture();
    let md = page(&bank, "weather/report/rounding");
    assert!(md.starts_with("---\ntitle: Değerler yuvarlanmaz\nikon: ⚖️\n"));
    assert!(md.contains(
        "**Tür:** Karar · **Durum:** Taslak · **Onay:** Onaysız · **Karar:** D12 · açık"
    ));
    assert!(md.contains("**Üst düğüm:** [Günlük rapor](overview.html)"));
    assert!(md.contains("[Grafikte aç](../../graph.html#n=weather/report/rounding)"));
    assert!(md.contains("ayrıntı [günlük raporda](overview.html)."));
}

#[test]
fn a_concern_page_lists_its_code_paths_and_incoming_relations() {
    let bank = fixture();
    let md = page(&bank, "weather/report/overview");
    assert!(md.contains(":::toggle Kod yolları\n- `src/Report.java`\n- `src/gone`\n:::"));
    assert!(md.ends_with(
        "## Gelen ilişkiler\n\n- **değiştirir:** [Değerler yuvarlanmaz](rounding.html) — Rapor için `rawValue` alanı eklenecek.\n"
    ));
}

#[test]
fn a_page_without_front_matter_takes_its_title_from_the_heading() {
    let md = page(&fixture(), "log");
    assert_eq!(
        md,
        "---\ntitle: Günlük\nikon: 🕓\n---\n\n\n- Banka kuruldu.\n"
    );
}
