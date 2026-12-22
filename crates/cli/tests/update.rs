//! Run the installed command shape with a local stand-in for GitHub.
#![cfg(unix)]

mod common;

use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::Path,
    process::Command,
    time::{Duration, SystemTime},
};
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
    let data_home = home.join("data");
    common::books_bank(&data_home);
    let mut command = Command::new(env!("CARGO_BIN_EXE_kb"));
    command
        .env("HOME", home)
        .env("PATH", home)
        .env("XDG_CACHE_HOME", home.join("cache"))
        .env("XDG_DATA_HOME", data_home)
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
    if env!("KB_BUILD_COMMIT").is_empty() {
        assert!(warning.is_empty());
        assert!(!home.path().join("requests").exists());
        return;
    }
    assert!(warning.contains("update available"), "{warning}");
    assert!(warning.contains("cargo install"), "{warning}");

    let cached = isolated_command(home.path(), r#"{"status":"identical"}"#)
        .args(["books", "show", "clean-code/overview", "--full"])
        .output()
        .expect("show full");
    assert!(cached.status.success());
    assert_eq!(
        cached.stdout,
        include_bytes!("../../markdown/tests/fixtures/books/clean-code/overview.md")
    );
    assert_eq!(cached.stderr, result.stderr);
    let requests = fs::read_to_string(home.path().join("requests")).expect("logged requests");
    assert_eq!(requests.lines().count(), 1);
    assert!(requests.contains("--max-time 2"));
    assert!(
        requests.contains("https://api.github.com/repos/saadettinBerber/knowledge-bank/compare/")
    );
    assert!(requests.contains(&format!("/{}...main", env!("KB_BUILD_COMMIT"))));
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
        assert_eq!(
            home.path().join("requests").exists(),
            !env!("KB_BUILD_COMMIT").is_empty()
        );
    }
}

#[test]
fn an_offline_check_is_cached_but_retried_after_an_hour() {
    if env!("KB_BUILD_COMMIT").is_empty() {
        return;
    }
    let home = TempDir::new().expect("isolated home");
    let mut kb = isolated_command(home.path(), r#"{"status":"ahead"}"#);
    kb.args(["tools", "show"]);

    let offline = kb.env("CURL_EXIT", "28").output().expect("offline");
    assert!(offline.status.success());
    assert!(offline.stderr.is_empty());
    let cached = kb.env_remove("CURL_EXIT").output().expect("cached");
    assert!(cached.status.success());
    assert!(cached.stderr.is_empty());

    let cache = home
        .path()
        .join("cache/knowledge-bank")
        .join(format!("update-{}", env!("KB_BUILD_COMMIT")));
    fs::File::open(cache)
        .expect("cached result")
        .set_modified(SystemTime::now() - Duration::from_secs(3601))
        .expect("expire check");
    let refreshed = kb.output().expect("retry");
    assert!(refreshed.status.success());
    assert!(String::from_utf8_lossy(&refreshed.stderr).contains("update available"));
}

#[test]
fn a_missing_curl_or_unusable_cache_does_not_interrupt_a_query() {
    let home = TempDir::new().expect("isolated home");
    let mut command = isolated_command(home.path(), r#"{"status":"ahead"}"#);
    command.args(["books", "show", "clean-code/overview"]);
    let blocked = command
        .env("XDG_CACHE_HOME", home.path().join("curl"))
        .output()
        .expect("cannot create cache under a file");
    assert!(blocked.status.success());
    assert!(blocked.stderr.is_empty());
    assert!(!home.path().join("requests").exists());

    let no_curl = command
        .env_remove("XDG_CACHE_HOME")
        .env("PATH", home.path().join("empty"))
        .output()
        .expect("no curl in PATH");
    assert!(no_curl.status.success());
    assert!(no_curl.stderr.is_empty());
    assert_eq!(no_curl.stdout, blocked.stdout);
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
