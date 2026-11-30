use knowledge_code::stale::{Cause, Stale, stale};
use knowledge_markdown::{Bank, read};
use std::path::Path;

fn fixture() -> Bank {
    read(&Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/station"))
        .expect("valid fixture")
}

fn changed(files: &[&str]) -> Vec<String> {
    files.iter().map(|file| file.to_string()).collect()
}

#[test]
fn nodes_citing_a_changed_file_folder_or_test_are_stale_and_their_dependents_listed() {
    let files = changed(&["README.md", "src/sensor/reader.rs", "tests/ReportTest.kt"]);
    assert_eq!(
        stale(&fixture(), &files),
        [
            Stale {
                id: "station/daily-report".into(),
                cause: Cause::Changed(changed(&["tests/ReportTest.kt"])),
            },
            Stale {
                id: "station/sensor-reading".into(),
                cause: Cause::Changed(changed(&["src/sensor/reader.rs"])),
            },
            Stale {
                id: "notes/units".into(),
                cause: Cause::DependsOn(changed(&["station/daily-report"])),
            },
        ]
    );
}

#[test]
fn a_file_nobody_cites_makes_nothing_stale() {
    let files = changed(&["README.md", "src/sensors.rs", "tests/DailyReportTest.kt"]);
    assert!(stale(&fixture(), &files).is_empty());
}
