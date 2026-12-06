mod common;

use common::{copy, git, kb, repo_with, write};
use std::path::{Path, PathBuf};

#[test]
fn stale_lists_nodes_citing_code_changed_since_the_banks_commit() {
    let work = tempfile::tempdir().expect("temp dir");
    let data_home = station_bank(work.path());

    let (all, _) = kb(&data_home, &["station", "stale"]);
    let (first, note) = kb(&data_home, &["station", "stale", "1"]);

    assert_eq!(
        all,
        "station/daily-report\tchanged\tsrc/report.rs\nnotes/units\tdepends-on\tstation/daily-report\n"
    );
    assert_eq!(first, "station/daily-report\tchanged\tsrc/report.rs\n");
    assert!(
        note.contains("kb: 1 more not shown; give a count of 2 to see all"),
        "{note}"
    );
}

fn station_bank(work: &Path) -> PathBuf {
    let repo = work.join("station-code");
    repo_with(&repo, &["src/sensor/reader.rs", "src/report.rs"]);
    let checked = git(&repo, &["rev-parse", "HEAD"]);
    write(&repo.join("src/report.rs"), "report, rounded");
    git(&repo, &["commit", "-q", "-am", "change"]);

    let bank = work.join("data/knowledge-bank/station");
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("../code/tests/fixtures/station");
    copy(&fixture, &bank);
    write(
        &bank.join("index.md"),
        &format!(
            "---\nx-repo: {}\nx-commit: {checked}\n---\n",
            repo.display()
        ),
    );

    work.join("data")
}
