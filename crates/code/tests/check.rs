use knowledge_code::{check::warnings_by_repository, git::GitError, source::sources};
use knowledge_markdown::{Bank, read};
use std::{collections::BTreeSet, path::Path};

const REPORT: &str = "station/daily-report";

fn fixture() -> Bank {
    read(&Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/station"))
        .expect("valid fixture")
}

fn bank(name: &str) -> Bank {
    read(
        &Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures")
            .join(name),
    )
    .expect("valid fixture")
}

fn files(paths: &[&str]) -> BTreeSet<String> {
    paths.iter().map(|path| path.to_string()).collect()
}

fn tracked_in_fleet(
    repo: &Path,
    beta: &[&str],
    fleet: &[&str],
) -> Result<BTreeSet<String>, GitError> {
    let present: &[&str] = if repo.ends_with("nowhere/alpha") {
        &["src/engine.rs", "src/flow.rs", "src/deep.rs"]
    } else if repo.ends_with("nowhere/beta") {
        beta
    } else if repo.ends_with("nowhere/fleet") {
        fleet
    } else {
        &[]
    };

    Ok(files(present))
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
    let found = warnings_by_repository(&fixture(), |_| Ok(files(&PRESENT)));

    assert_eq!(found, Vec::<String>::new());
}

#[test]
fn a_cited_file_the_repository_no_longer_has_is_reported() {
    let found = warnings_by_repository(&fixture(), |_| {
        Ok(files(&[PRESENT[0], PRESENT[1], PRESENT[3], PRESENT[4]]))
    });
    assert_eq!(found, [format!("uyarı: {REPORT}: yol yok: src/legacy.rs")]);
}

#[test]
fn a_cited_folder_is_present_while_a_file_is_inside_it() {
    let found = warnings_by_repository(&fixture(), |_| Ok(files(&PRESENT[1..])));
    assert_eq!(
        found,
        ["uyarı: station/sensor-reading: yol yok: src/sensor"]
    );
}

#[test]
fn a_cited_test_class_the_repository_no_longer_has_is_reported() {
    let found = warnings_by_repository(&fixture(), |_| Ok(files(&PRESENT[..4])));
    assert_eq!(found, [format!("uyarı: {REPORT}: test yok: ArchiveTest")]);
}

#[test]
fn an_unreadable_repository_is_one_warning_not_a_failure() {
    let found = warnings_by_repository(&fixture(), |_| Err(GitError::NoRepository));

    assert_eq!(found.len(), 1);
    assert!(found[0].ends_with("nowhere/station okunamadı, kod yolları denetlenmedi"));
}

#[test]
fn a_path_missing_in_its_own_repository_is_reported_even_when_another_repository_has_it() {
    let found = warnings_by_repository(&bank("fleet"), |repo| {
        tracked_in_fleet(repo, &[], &["src/old.rs", "src/draft.rs"])
    });

    assert_eq!(found, ["uyarı: beta/flow: yol yok: src/flow.rs"]);
}

#[test]
fn an_unreadable_repository_is_one_warning_per_repository() {
    let found = warnings_by_repository(&bank("fleet"), |_| Err(GitError::NoRepository));

    assert_eq!(found.len(), 5);
    for (warning, repository) in found
        .iter()
        .zip(["alpha", "beta", "fleet", "half", "numeric"])
    {
        assert!(
            warning.ends_with(&format!(
                "nowhere/{repository} okunamadı, kod yolları denetlenmedi"
            )),
            "{warning}"
        );
    }
}

#[test]
fn an_untyped_page_citing_a_missing_path_is_still_checked() {
    let found = warnings_by_repository(&bank("fleet"), |repo| {
        tracked_in_fleet(repo, &["src/flow.rs"], &["src/old.rs"])
    });

    assert_eq!(found, ["uyarı: legacy/draft: yol yok: src/draft.rs"]);
}

#[test]
fn sources_lists_every_page_with_a_repository_in_id_order() {
    let fleet = bank("fleet");

    let ids: Vec<&str> = sources(&fleet).map(|(id, _)| id).collect();

    assert_eq!(
        ids,
        [
            "alpha/deep/leaf",
            "alpha/deep/overview",
            "alpha/flow",
            "alpha/inner/note",
            "alpha/inner/overview",
            "alpha/overview",
            "beta/flow",
            "beta/overview",
            "emptyrepo/note",
            "emptyrepo/overview",
            "half/note",
            "half/overview",
            "index",
            "late/note",
            "late/overview",
            "legacy/draft",
            "legacy/note",
            "legacy/overview",
            "log",
            "numeric/note",
            "numeric/overview",
        ]
    );
    assert_eq!(sources(&bank("bare")).count(), 0);
}
