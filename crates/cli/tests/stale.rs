mod common;

use common::{copy, git, kb, repo_with, write};
use std::{
    path::{Path, PathBuf},
    process::{Command, Output},
};

const FLOW_PAGE: &str = "---\ntype: Note\nx-paths: [src/flow.rs]\n---\n\n# Akış\n";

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

#[test]
fn stale_lists_a_node_whose_file_changed_in_its_own_repository_and_none_from_the_other() {
    let work = tempfile::tempdir().expect("temp dir");
    let data_home = two_repository_bank(work.path());

    let (out, _) = kb(&data_home, &["fleet", "stale"]);

    assert_eq!(out, "alpha/flow\tchanged\tsrc/flow.rs\n");
}

#[test]
fn stale_lists_a_dependent_in_another_repository_as_depends_on() {
    let work = tempfile::tempdir().expect("temp dir");
    let data_home = two_repository_bank(work.path());
    add_alpha_relation(&data_home);

    let (out, _) = kb(&data_home, &["fleet", "stale"]);

    assert_eq!(
        out,
        "alpha/flow\tchanged\tsrc/flow.rs\nbeta/flow\tdepends-on\talpha/flow\n"
    );
}

#[test]
fn a_subsystem_with_a_repository_and_no_commit_fails_with_the_no_commit_code() {
    let work = tempfile::tempdir().expect("temp dir");
    let bank = half_repository_bank(work.path());
    let output = kb_failure(&bank, &["fleet", "stale", "--json"]);

    assert_no_commit_failure(&output);
}

fn kb_failure(data_home: &Path, arguments: &[&str]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_kb"));
    command.args(arguments).env("XDG_DATA_HOME", data_home);
    command.output().expect("kb runs")
}

fn assert_no_commit_failure(output: &Output) {
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains(r#""code":"no_commit""#), "{stderr}");
}

struct Repository {
    path: PathBuf,
    checked: String,
}

impl Repository {
    fn committed(work: &Path, name: &str) -> Self {
        let path = work.join(name);
        repo_with(&path, &["src/flow.rs"]);
        let checked = git(&path, &["rev-parse", "HEAD"]);
        Self { path, checked }
    }

    fn change(&self, file: &str) {
        write(&self.path.join(file), "changed");
        git(&self.path, &["commit", "-q", "-am", "change"]);
    }
}

fn two_repository_bank(work: &Path) -> PathBuf {
    let alpha = Repository::committed(work, "alpha-code");
    let beta = Repository::committed(work, "beta-code");
    alpha.change("src/flow.rs");
    let bank = work.join("data/knowledge-bank/fleet");
    write(&bank.join("index.md"), "---\ntitle: Filo\n---\n");
    write(&bank.join("alpha/overview.md"), &subsystem(&alpha));
    write(&bank.join("beta/overview.md"), &subsystem(&beta));
    write(&bank.join("alpha/flow.md"), FLOW_PAGE);
    write(&bank.join("beta/flow.md"), FLOW_PAGE);
    work.join("data")
}

fn half_repository_bank(work: &Path) -> PathBuf {
    let repo = repo_with_one_file(work, "half-code");
    let bank = work.join("data/knowledge-bank/fleet");
    write_half_bank(&bank, &repo);
    work.join("data")
}

fn repo_with_one_file(work: &Path, name: &str) -> PathBuf {
    let repo = work.join(name);
    repo_with(&repo, &["src/flow.rs"]);
    repo
}

fn write_half_bank(bank: &Path, repo: &Path) {
    write(&bank.join("index.md"), "---\ntitle: Filo\n---\n");
    write(&bank.join("alpha/overview.md"), &half_subsystem(repo));
    write(&bank.join("alpha/flow.md"), FLOW_PAGE);
}

fn half_subsystem(repo: &Path) -> String {
    format!("---\ntype: Subsystem\nx-repo: {}\n---\n", repo.display())
}

fn add_alpha_relation(data_home: &Path) {
    let flow = data_home.join("knowledge-bank/fleet/beta/flow.md");
    let linked = format!(
        "{FLOW_PAGE}\n## İlişkiler\n\n- **kullanır:** [Alfa akışı](../alpha/flow.md) — akışı izler.\n"
    );
    write(&flow, &linked);
}

fn subsystem(repo: &Repository) -> String {
    format!(
        "---\ntype: Subsystem\ntitle: Alt sistem\nx-repo: {}\nx-branch: main\nx-commit: \"{}\"\n---\n",
        repo.path.display(),
        repo.checked
    )
}
