use knowledge_code::check::{check, warnings};
use knowledge_markdown::{Bank, read};
use std::{collections::BTreeSet, path::Path};

const REPORT: &str = "station/daily-report";

fn fixture() -> Bank {
    read(&Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/station"))
        .expect("valid fixture")
}

fn files(paths: &[&str]) -> BTreeSet<String> {
    paths.iter().map(|path| path.to_string()).collect()
}

const PRESENT: [&str; 5] = [
    "src/sensor/reader.rs",
    "src/report.rs",
    "src/legacy.rs",
    "tests/ReportTest.java",
    "tests/ArchiveTest.kt",
];

#[test]
fn nothing_is_reported_while_every_cited_path_and_test_exists() {
    assert_eq!(warnings(&fixture(), &files(&PRESENT)), Vec::<String>::new());
}

#[test]
fn a_cited_file_the_repository_no_longer_has_is_reported() {
    let found = warnings(
        &fixture(),
        &files(&[PRESENT[0], PRESENT[1], PRESENT[3], PRESENT[4]]),
    );
    assert_eq!(found, [format!("uyarı: {REPORT}: yol yok: src/legacy.rs")]);
}

#[test]
fn a_cited_folder_is_present_while_a_file_is_inside_it() {
    let found = warnings(&fixture(), &files(&PRESENT[1..]));
    assert_eq!(
        found,
        ["uyarı: station/sensor-reading: yol yok: src/sensor"]
    );
}

#[test]
fn a_cited_test_class_the_repository_no_longer_has_is_reported() {
    let found = warnings(&fixture(), &files(&PRESENT[..4]));
    assert_eq!(found, [format!("uyarı: {REPORT}: test yok: ArchiveTest")]);
}

#[test]
fn an_unreadable_repository_is_one_warning_not_a_failure() {
    let found = check(&fixture());
    assert_eq!(found.len(), 1);
    assert!(found[0].ends_with("nowhere/station okunamadı, kod yolları denetlenmedi"));
}
