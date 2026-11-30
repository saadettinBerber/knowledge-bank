use std::{fs, path::Path, process::Command};

/// git without the machine's own settings, so the test runs the same everywhere.
fn git(repo: &Path, arguments: &[&str]) -> String {
    let done = Command::new("git")
        .args(["-c", "user.name=Test", "-c", "user.email=test@example.com"])
        .args([
            "-c",
            "commit.gpgsign=false",
            "-c",
            "init.defaultBranch=main",
        ])
        .args(arguments)
        .current_dir(repo)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .expect("git runs");
    assert!(
        done.status.success(),
        "{}",
        String::from_utf8_lossy(&done.stderr)
    );
    String::from_utf8_lossy(&done.stdout).trim().to_string()
}

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().expect("file has a folder")).expect("create folder");
    fs::write(path, text).expect("write file");
}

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
fn stale_lists_nodes_citing_code_changed_since_the_banks_commit() {
    let work = tempfile::tempdir().expect("temp dir");
    let repo = work.path().join("station-code");
    write(&repo.join("src/sensor/reader.rs"), "read");
    write(&repo.join("src/report.rs"), "report");
    git(&repo, &["init", "-q"]);
    git(&repo, &["add", "."]);
    git(&repo, &["commit", "-q", "-m", "start"]);
    let checked = git(&repo, &["rev-parse", "HEAD"]);
    write(&repo.join("src/report.rs"), "report, rounded");
    git(&repo, &["commit", "-q", "-am", "change"]);

    let bank = work.path().join("data/knowledge-bank/station");
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("../code/tests/fixtures/station");
    copy(&fixture, &bank);
    let index = format!(
        "---\nx-repo: {}\nx-commit: {checked}\n---\n",
        repo.display()
    );
    write(&bank.join("index.md"), &index);

    let kb = |arguments: &[&str]| {
        let output = Command::new(env!("CARGO_BIN_EXE_kb"))
            .args(arguments)
            .env("XDG_DATA_HOME", work.path().join("data"))
            .output()
            .expect("kb runs");
        let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
        assert!(output.status.success(), "{stderr}");
        (String::from_utf8_lossy(&output.stdout).into_owned(), stderr)
    };

    let (all, _) = kb(&["station", "stale"]);
    assert_eq!(
        all,
        "station/daily-report\tchanged\tsrc/report.rs\nnotes/units\tdepends-on\tstation/daily-report\n"
    );
    let (first, note) = kb(&["station", "stale", "1"]);
    assert_eq!(first, "station/daily-report\tchanged\tsrc/report.rs\n");
    assert!(
        note.contains("kb: 1 more not shown; give a count of 2 to see all"),
        "{note}"
    );
}
