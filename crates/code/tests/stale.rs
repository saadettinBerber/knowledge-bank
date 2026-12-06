use knowledge_code::stale::{Cause, Stale, stale};
use knowledge_markdown::{Bank, read};
use std::path::Path;

fn fixture() -> Bank {
    read(&Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/station"))
        .expect("valid fixture")
}

fn fleet() -> Bank {
    read(&Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/fleet"))
        .expect("valid fixture")
}

fn changed(files: &[&str]) -> Vec<String> {
    files.iter().map(|file| file.to_string()).collect()
}

#[test]
fn nodes_citing_a_changed_file_folder_or_test_are_stale_and_their_dependents_listed() {
    let files = changed(&["README.md", "src/sensor/reader.rs", "tests/ReportTest.kt"]);
    assert_eq!(
        stale(&fixture(), |_| &files),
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
    assert!(stale(&fixture(), |_| &files).is_empty());
}

#[test]
fn a_node_is_stale_only_for_the_files_the_changed_lookup_gives_it() {
    let (changed_nodes, _) = split_by_cause(stale_when_alpha_flow_changed());

    assert_eq!(changed_nodes, [changed_alpha_flow()]);
}

#[test]
fn a_dependent_of_a_stale_node_is_listed_whatever_its_subsystem() {
    let (_, dependents) = split_by_cause(stale_when_alpha_flow_changed());

    assert_eq!(dependents, [depends_on_alpha_flow()]);
}

fn stale_when_alpha_flow_changed() -> Vec<Stale> {
    let bank = fleet();
    let files = changed(&["src/flow.rs"]);

    stale(&bank, |id| changed_files_of(id, &files))
}

fn changed_files_of<'a>(id: &str, alpha_flow_files: &'a [String]) -> &'a [String] {
    match id {
        "alpha/flow" => alpha_flow_files,
        _ => &[],
    }
}

fn split_by_cause(found: Vec<Stale>) -> (Vec<Stale>, Vec<Stale>) {
    found
        .into_iter()
        .partition(|stale| matches!(stale.cause, Cause::Changed(_)))
}

fn changed_alpha_flow() -> Stale {
    Stale {
        id: "alpha/flow".into(),
        cause: Cause::Changed(changed(&["src/flow.rs"])),
    }
}

fn depends_on_alpha_flow() -> Stale {
    Stale {
        id: "legacy/note".into(),
        cause: Cause::DependsOn(changed(&["alpha/flow"])),
    }
}
