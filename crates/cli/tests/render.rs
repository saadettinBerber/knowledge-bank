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
