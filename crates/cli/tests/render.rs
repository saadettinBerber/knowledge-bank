use std::{fs, path::Path, process::Command};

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

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().expect("file has a folder")).expect("create folder");
    fs::write(path, text).expect("write file");
}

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

#[test]
fn render_writes_the_html_into_the_bank_and_reports_warnings() {
    let data_home = tempfile::tempdir().expect("temp dir");
    let bank = data_home.path().join("knowledge-bank/concerns");
    let fixture =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../software-concerns/tests/fixtures/concerns");
    copy(&fixture, &bank);

    let output = Command::new(env!("CARGO_BIN_EXE_kb"))
        .args(["concerns", "render"])
        .current_dir("/")
        .env("XDG_DATA_HOME", data_home.path())
        .output()
        .expect("kb runs");

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(bank.join("html/graph.html").is_file());
    assert!(String::from_utf8_lossy(&output.stdout).starts_with("5 sayfa ve graf üretildi."));
    assert!(String::from_utf8_lossy(&output.stderr).contains("kod yolları denetlenmedi"));
}

#[test]
fn x_view_principles_draws_the_bank_with_the_principles_view() {
    let data_home = tempfile::tempdir().expect("temp dir");
    let bank = data_home.path().join("knowledge-bank/principles");
    let fixture =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../principles/tests/fixtures/principles");
    copy(&fixture, &bank);

    let output = Command::new(env!("CARGO_BIN_EXE_kb"))
        .args(["principles", "render"])
        .current_dir("/")
        .env("XDG_DATA_HOME", data_home.path())
        .output()
        .expect("kb runs");

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let graph = fs::read_to_string(bank.join("html/graph.html")).expect("graph page written");
    assert!(graph.contains("principles-positions"));
}

#[test]
fn an_unknown_view_fails_with_its_own_code() {
    let data_home = tempfile::tempdir().expect("temp dir");
    let bank = data_home.path().join("knowledge-bank/recipes");
    fs::create_dir_all(&bank).expect("create bank");
    fs::write(bank.join("index.md"), "---\nx-view: recipes\n---\n").expect("write index");

    let output = Command::new(env!("CARGO_BIN_EXE_kb"))
        .args(["recipes", "render", "--json"])
        .env("XDG_DATA_HOME", data_home.path())
        .output()
        .expect("kb runs");

    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stderr).contains(r#""code":"unknown_view""#));
    assert!(!bank.join("html").exists());
}

#[test]
fn render_warns_about_a_missing_path_against_the_right_repository() {
    let work = tempfile::tempdir().expect("temp dir");
    let weather = work.path().join("weather-code");
    let collection = work.path().join("collection-code");
    write(&weather.join("src/Report.java"), "report");
    write(&weather.join("tests/ReportTest.java"), "test");
    write(&collection.join("src/gone"), "gone");
    for repo in [&weather, &collection] {
        git(repo, &["init", "-q"]);
        git(repo, &["add", "."]);
        git(repo, &["commit", "-q", "-m", "start"]);
    }
    let weather_commit = git(&weather, &["rev-parse", "HEAD"]);
    let collection_commit = git(&collection, &["rev-parse", "HEAD"]);

    let bank = work.path().join("data/knowledge-bank/concerns");
    let fixture =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../software-concerns/tests/fixtures/concerns");
    copy(&fixture, &bank);
    write(
        &bank.join("index.md"),
        "---\ntitle: Örnek kaygılar\n---\n\n# Örnek kaygılar\n",
    );
    write(
        &bank.join("weather/overview.md"),
        &format!(
            "---\ntype: Subsystem\ntitle: Hava istasyonu\nx-repo: {}\nx-commit: \"{weather_commit}\"\n---\n",
            weather.display()
        ),
    );
    write(
        &bank.join("collection/overview.md"),
        &format!(
            "---\ntype: Subsystem\ntitle: Koleksiyon\nx-repo: {}\nx-commit: \"{collection_commit}\"\n---\n",
            collection.display()
        ),
    );
    write(
        &bank.join("collection/intake.md"),
        "---\ntype: Concern\ntitle: Giriş\nx-paths: [src/gone]\n---\n",
    );

    let output = Command::new(env!("CARGO_BIN_EXE_kb"))
        .args(["concerns", "render"])
        .current_dir("/")
        .env("XDG_DATA_HOME", work.path().join("data"))
        .output()
        .expect("kb runs");

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{stderr}");
    assert!(
        stderr.contains("uyarı: weather/report/overview: yol yok: src/gone"),
        "{stderr}"
    );
    assert!(
        stderr.contains("uyarı: weather/report/overview: test yok: GoneTest"),
        "{stderr}"
    );
    assert!(!stderr.contains("collection/intake"), "{stderr}");
}
