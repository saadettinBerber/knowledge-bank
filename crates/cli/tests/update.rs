//! Run the installed command shape with a local stand-in for GitHub.
#![cfg(unix)]

use std::{fs, os::unix::fs::PermissionsExt, path::Path, process::Command};
use tempfile::TempDir;

fn isolated_command(home: &Path, response: &str) -> Command {
    let curl = home.join("curl");
    fs::write(
        &curl,
        r#"#!/bin/sh
echo "$@" >> "$HOME/requests"
echo "$RESPONSE"
exit "${CURL_EXIT:-0}"
"#,
    )
    .expect("write fake curl");
    fs::set_permissions(curl, fs::Permissions::from_mode(0o700)).expect("make curl executable");
    let mut command = Command::new(env!("CARGO_BIN_EXE_kb"));
    command
        .env("HOME", home)
        .env("PATH", home)
        .env("XDG_CACHE_HOME", home.join("cache"))
        .env(
            "XDG_DATA_HOME",
            Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures"),
        )
        .env_remove("KB_NO_UPDATE_CHECK")
        .env_remove("CURL_EXIT")
        .env("RESPONSE", response);
    command
}

#[test]
fn a_newer_main_warns_on_stderr_and_reuses_the_check_across_commands() {
    let home = TempDir::new().expect("isolated home");
    let mut command = isolated_command(home.path(), r#"{"status":"ahead"}"#);
    let result = command
        .args(["books", "show", "clean-code/overview", "--json"])
        .output()
        .expect("show");

    assert!(result.status.success());
    let node: serde_json::Value = serde_json::from_slice(&result.stdout).expect("unchanged JSON");
    assert_eq!(node["title"], "Clean Code");
    let warning = String::from_utf8_lossy(&result.stderr);
    assert!(warning.contains("update available"), "{warning}");
    assert!(warning.contains("cargo install"), "{warning}");

    let cached = isolated_command(home.path(), r#"{"status":"identical"}"#)
        .args(["books", "show", "clean-code/overview", "--full"])
        .output()
        .expect("show full");
    assert!(cached.status.success());
    assert_eq!(
        cached.stdout,
        include_bytes!("fixtures/knowledge-bank/books/clean-code/overview.md")
    );
    assert_eq!(cached.stderr, result.stderr);
    let requests = fs::read_to_string(home.path().join("requests")).expect("logged requests");
    assert_eq!(requests.lines().count(), 1);
    assert!(requests.contains("--max-time 2"));
    assert!(
        requests.contains("https://api.github.com/repos/saadettinBerber/knowledge-bank/compare/")
    );
    assert!(requests.contains("...main"));
    assert!(!requests.contains("books"));
}

#[test]
fn only_a_successful_ahead_comparison_warns() {
    for (response, exit) in [
        (r#"{"status":"identical"}"#, "0"),
        (r#"{"status":"behind"}"#, "0"),
        (r#"{"status":"diverged"}"#, "0"),
        ("not JSON", "0"),
        (r#"{"status":"ahead"}"#, "28"),
    ] {
        let home = TempDir::new().expect("isolated home");
        let result = isolated_command(home.path(), response)
            .env("CURL_EXIT", exit)
            .args(["tools", "show"])
            .output()
            .expect("tools show");
        assert!(result.status.success());
        assert!(result.stderr.is_empty(), "{response}, exit {exit}");
        assert!(home.path().join("requests").exists());
    }
}

#[test]
fn opting_out_or_failing_a_query_skips_the_check() {
    let home = TempDir::new().expect("isolated home");
    let disabled = isolated_command(home.path(), r#"{"status":"ahead"}"#)
        .env("KB_NO_UPDATE_CHECK", "1")
        .args(["tools", "show"])
        .output()
        .expect("tools show");
    assert!(disabled.status.success());
    assert!(disabled.stderr.is_empty());

    let failure = isolated_command(home.path(), r#"{"status":"ahead"}"#)
        .args(["books", "show", "unknown", "--json"])
        .output()
        .expect("unknown node");
    assert_eq!(failure.status.code(), Some(1));
    let error: serde_json::Value = serde_json::from_slice(&failure.stderr).expect("one JSON error");
    assert_eq!(error["error"]["code"], "not_found");
    assert!(!home.path().join("requests").exists());
}
