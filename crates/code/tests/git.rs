use knowledge_code::git::{GitError, changed_files_by_page, changed_since, tracked_files};
use knowledge_markdown::{Bank, read};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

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

fn fixture(name: &str) -> Bank {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name);
    read(&path).expect("valid fixture")
}

fn no_commit_named_by(page: &str) -> GitError {
    GitError::NoCommit {
        repo_named_by: page.into(),
    }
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

#[test]
fn changed_files_are_asked_from_each_repository_at_its_own_commit() {
    let work = tempfile::tempdir().expect("temp dir");
    let bank = two_repository_bank(work.path());

    let changed = changed_files_by_page(&bank).expect("both repositories are readable");

    assert_eq!(
        changed.keys().map(String::as_str).collect::<Vec<_>>(),
        ["alpha/flow", "alpha/overview", "beta/flow", "beta/overview"]
    );
    assert_eq!(paths(&changed["alpha/flow"]), ["src/flow.rs"]);
    assert_eq!(paths(&changed["alpha/overview"]), ["src/flow.rs"]);
    assert!(changed["beta/flow"].is_empty());
    assert!(changed["beta/overview"].is_empty());
}

#[test]
fn a_bank_whose_pages_name_no_repository_is_a_no_repository_error() {
    let bank = read(&Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/bare"))
        .expect("valid fixture");

    let changed = changed_files_by_page(&bank);

    assert!(matches!(changed, Err(GitError::NoRepository)));
}

#[test]
fn an_index_repository_without_typed_pages_is_not_an_error() {
    let work = tempfile::tempdir().expect("temp dir");
    let repo = Repository::committed(work.path(), "index-code");
    let bank = index_bank(work.path(), &repo);

    let changed = changed_files_by_page(&bank).expect("the index repository is readable");

    assert_eq!(
        changed.keys().map(String::as_str).collect::<Vec<_>>(),
        ["index", "log"]
    );
    assert!(changed.values().all(|files| files.is_empty()));
}

#[test]
fn a_page_with_a_repository_and_no_commit_names_the_page_that_named_the_repository() {
    let error =
        changed_files_by_page(&fixture("fleet")).expect_err("half/overview names no commit");

    assert!(matches!(
        &error,
        GitError::NoCommit { repo_named_by } if repo_named_by.as_str() == "half/overview"
    ));
    let message = error.to_string();
    assert!(message.contains("half/overview"), "{message}");
    assert!(message.contains("quoted text"), "{message}");
    assert!(message.contains("bare number reads as absent"), "{message}");
}

#[test]
fn a_missing_repository_message_says_where_to_write_it() {
    let error = changed_files_by_page(&fixture("bare")).expect_err("no page names a repository");

    let message = error.to_string();
    assert!(message.contains("index.md"), "{message}");
    assert!(message.contains("overview.md"), "{message}");
}

#[test]
fn control_characters_are_escaped_in_an_error_message() {
    let error = no_commit_named_by("a\nb");

    let message = error.to_string();

    assert!(!message.contains('\n'), "{message}");
    assert!(message.contains(r"a\nb"), "{message}");
}

struct Repository {
    path: PathBuf,
    checked: String,
}

impl Repository {
    fn committed(work: &Path, name: &str) -> Self {
        let path = work.join(name);
        write(&path, "src/flow.rs", name);
        git(&path, &["init", "-q"]);
        git(&path, &["add", "."]);
        git(&path, &["commit", "-q", "-m", "start"]);
        let checked = git(&path, &["rev-parse", "HEAD"]);
        Self { path, checked }
    }

    fn change(&self, file: &str) {
        write(&self.path, file, "changed");
        git(&self.path, &["commit", "-q", "-am", "change"]);
    }
}

fn two_repository_bank(work: &Path) -> Bank {
    let alpha = Repository::committed(work, "alpha");
    let beta = Repository::committed(work, "beta");
    alpha.change("src/flow.rs");
    let pages = [
        ("index.md", "---\ntitle: İki depo\n---\n".to_string()),
        ("log.md", "# Günlük\n".to_string()),
        ("alpha/overview.md", subsystem(&alpha)),
        ("beta/overview.md", subsystem(&beta)),
        ("alpha/flow.md", flow_page()),
        ("beta/flow.md", flow_page()),
    ];
    write_bank(work, &pages)
}

fn index_bank(work: &Path, repo: &Repository) -> Bank {
    let pages = [
        ("index.md", index_page(repo)),
        ("log.md", "# Günlük\n".to_string()),
    ];
    write_bank(work, &pages)
}

fn write_bank(work: &Path, pages: &[(&str, String)]) -> Bank {
    let bank = work.join("bank");
    for (file, text) in pages {
        write(&bank, file, text);
    }
    read(&bank).expect("valid bank")
}

fn subsystem(repo: &Repository) -> String {
    format!(
        "---\ntype: Subsystem\nx-repo: {}\nx-commit: \"{}\"\n---\n",
        repo.path.display(),
        repo.checked
    )
}

fn index_page(repo: &Repository) -> String {
    format!(
        "---\nx-repo: {}\nx-commit: \"{}\"\n---\n",
        repo.path.display(),
        repo.checked
    )
}

fn flow_page() -> String {
    "---\ntype: Note\nx-paths: [src/flow.rs]\n---\n\n# Akış\n".to_string()
}

fn paths(files: &[String]) -> Vec<&str> {
    files.iter().map(String::as_str).collect()
}
