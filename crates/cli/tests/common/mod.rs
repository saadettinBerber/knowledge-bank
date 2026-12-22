// Each test file uses only some of these helpers.
#![allow(dead_code)]

use std::{fs, path::Path, process::Command};

/// git without the machine's own settings, so the test runs the same everywhere.
pub fn git(repo: &Path, arguments: &[&str]) -> String {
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

pub fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().expect("file has a folder")).expect("create folder");
    fs::write(path, text).expect("write file");
}

pub fn copy(from: &Path, to: &Path) {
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

/// Puts a copy of the markdown crate's `books` fixture into `data_home` as the `books` bank.
pub fn books_bank(data_home: &Path) {
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("../markdown/tests/fixtures/books");
    copy(&fixture, &data_home.join("knowledge-bank/books"));
}

pub fn repo_with(repo: &Path, files: &[&str]) {
    for file in files {
        write(&repo.join(file), file);
    }
    git(repo, &["init", "-q"]);
    git(repo, &["add", "."]);
    git(repo, &["commit", "-q", "-m", "start"]);
}

pub fn kb(data_home: &Path, arguments: &[&str]) -> (String, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_kb"))
        .args(arguments)
        .env("KB_NO_UPDATE_CHECK", "1")
        .env("XDG_DATA_HOME", data_home)
        .output()
        .expect("kb runs");
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(output.status.success(), "{stderr}");
    (String::from_utf8_lossy(&output.stdout).into_owned(), stderr)
}
