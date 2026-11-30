use knowledge_code::git::{changed_since, tracked_files};
use std::{fs, path::Path, process::Command};

/// Runs git without the machine's own settings (hooks, identity, signing), so the test
/// behaves the same everywhere.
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

fn write(repo: &Path, file: &str, text: &str) {
    let path = repo.join(file);
    fs::create_dir_all(path.parent().expect("file has a folder")).expect("create folder");
    fs::write(path, text).expect("write file");
}

#[test]
fn files_changed_since_a_commit_include_edits_additions_deletions_and_both_sides_of_a_rename() {
    let repo = tempfile::tempdir().expect("temp dir");
    let repo = repo.path();
    git(repo, &["init", "-q"]);
    write(repo, "src/sensor/reader.rs", "read");
    write(repo, "src/report.rs", "report");
    write(repo, "src/legacy.rs", "old");
    write(repo, "README.md", "station");
    git(repo, &["add", "."]);
    git(repo, &["commit", "-q", "-m", "start"]);
    let checked = git(repo, &["rev-parse", "HEAD"]);

    write(repo, "src/sensor/reader.rs", "read twice");
    write(repo, "tests/ReportTest.kt", "test");
    git(repo, &["rm", "-q", "src/legacy.rs"]);
    git(repo, &["mv", "src/report.rs", "src/daily.rs"]);
    git(repo, &["add", "."]);
    git(repo, &["commit", "-q", "-m", "change"]);
    write(repo, "README.md", "uncommitted edit");

    let changed = changed_since(repo, &checked).expect("git diff works");
    assert_eq!(
        changed,
        [
            "src/daily.rs",
            "src/legacy.rs",
            "src/report.rs",
            "src/sensor/reader.rs",
            "tests/ReportTest.kt"
        ]
    );
    let tracked = tracked_files(repo).expect("git ls-files works");
    assert!(tracked.contains("src/daily.rs") && !tracked.contains("src/legacy.rs"));
}

#[test]
fn an_unknown_commit_is_an_error_not_an_empty_list() {
    let repo = tempfile::tempdir().expect("temp dir");
    git(repo.path(), &["init", "-q"]);
    assert!(changed_since(repo.path(), "0000000").is_err());
}
