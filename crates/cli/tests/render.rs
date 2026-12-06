mod common;

use common::{copy, git, kb, repo_with, write};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

#[test]
fn render_writes_the_html_into_the_bank_and_reports_warnings() {
    let data_home = tempfile::tempdir().expect("temp dir");
    let bank = data_home.path().join("knowledge-bank/concerns");
    copy(&concerns_fixture(), &bank);

    let (stdout, stderr) = kb(data_home.path(), &["concerns", "render"]);

    assert!(bank.join("html/graph.html").is_file());
    assert!(stdout.starts_with("5 sayfa ve graf üretildi."));
    assert!(stderr.contains("kod yolları denetlenmedi"));
}

#[test]
fn render_warns_about_a_missing_path_against_the_right_repository() {
    let work = tempfile::tempdir().expect("temp dir");

    let (_, stderr) = kb(&two_repository_bank(work.path()), &["concerns", "render"]);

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

#[test]
fn x_view_principles_draws_the_bank_with_the_principles_view() {
    let data_home = tempfile::tempdir().expect("temp dir");
    let bank = data_home.path().join("knowledge-bank/principles");
    let fixture =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../principles/tests/fixtures/principles");
    copy(&fixture, &bank);

    kb(data_home.path(), &["principles", "render"]);

    let graph = fs::read_to_string(bank.join("html/graph.html")).expect("graph page written");
    assert!(graph.contains("principles-positions"));
}

#[test]
fn an_unknown_view_fails_with_its_own_code() {
    let data_home = tempfile::tempdir().expect("temp dir");
    let bank = data_home.path().join("knowledge-bank/recipes");
    fs::create_dir_all(&bank).expect("create bank");
    write(&bank.join("index.md"), "---\nx-view: recipes\n---\n");

    let output = Command::new(env!("CARGO_BIN_EXE_kb"))
        .args(["recipes", "render", "--json"])
        .env("XDG_DATA_HOME", data_home.path())
        .output()
        .expect("kb runs");

    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stderr).contains(r#""code":"unknown_view""#));
    assert!(!bank.join("html").exists());
}

fn two_repository_bank(work: &Path) -> PathBuf {
    let weather = work.join("weather-code");
    let collection = work.join("collection-code");
    repo_with(&weather, &["src/Report.java", "tests/ReportTest.java"]);
    repo_with(&collection, &["src/gone"]);

    let bank = work.join("data/knowledge-bank/concerns");
    copy(&concerns_fixture(), &bank);
    write(
        &bank.join("index.md"),
        "---\ntitle: Örnek kaygılar\n---\n\n# Örnek kaygılar\n",
    );
    write_subsystem(&bank, "weather", &weather);
    write_subsystem(&bank, "collection", &collection);
    write(
        &bank.join("collection/intake.md"),
        "---\ntype: Concern\ntitle: Giriş\nx-paths: [src/gone]\n---\n",
    );

    work.join("data")
}

fn write_subsystem(bank: &Path, folder: &str, repo: &Path) {
    let commit = git(repo, &["rev-parse", "HEAD"]);
    write(
        &bank.join(folder).join("overview.md"),
        &format!(
            "---\ntype: Subsystem\ntitle: {folder}\nx-repo: {}\nx-commit: \"{commit}\"\n---\n",
            repo.display()
        ),
    );
}

fn concerns_fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../software-concerns/tests/fixtures/concerns")
}
