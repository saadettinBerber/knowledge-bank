mod common;

use serde_json::{Value, json};
use std::process::{Command, Output};

/// Runs `kb` from `/`, with the `books` fixture in the XDG data home.
fn kb(arguments: &[&str]) -> Output {
    let data_home = tempfile::tempdir().expect("temp dir");
    common::books_bank(data_home.path());
    Command::new(env!("CARGO_BIN_EXE_kb"))
        .args(arguments)
        .current_dir("/")
        .env("KB_NO_UPDATE_CHECK", "1")
        .env("XDG_DATA_HOME", data_home.path())
        .output()
        .expect("kb runs")
}

const CHAPTER: &str = "clean-code/error-handling";
const MARKDOWN: &str =
    include_str!("../../markdown/tests/fixtures/books/clean-code/error-handling.md");

fn kb_json(arguments: &[&str]) -> Value {
    let output = kb(arguments);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).expect("stdout is JSON")
}

#[test]
fn show_full_prints_the_original_markdown_including_front_matter() {
    let output = kb(&["books", "show", CHAPTER, "--full"]);

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(output.stdout, MARKDOWN.as_bytes());
}

#[test]
fn only_full_json_adds_markdown_to_the_summary() {
    let mut summary = kb_json(&["books", "show", CHAPTER, "--json"]);
    assert_eq!(summary["id"], CHAPTER);
    assert!(summary.get("markdown").is_none());

    let full = kb_json(&["books", "show", "--full", CHAPTER, "--json"]);

    summary["markdown"] = json!(MARKDOWN);
    assert_eq!(full, summary);
}

#[test]
fn show_full_keeps_the_status_of_an_unwritten_target() {
    let id = "clean-code/functions";
    let answer = kb_json(&["books", "show", id, "--json", "--full"]);

    assert_eq!(answer, json!({"id": id, "status": "not written yet"}));
}

#[test]
fn show_full_only_reads_nodes_of_the_bank() {
    for id in ["index", "../books/clean-code/error-handling", "nope"] {
        let output = kb(&["books", "show", id, "--full", "--json"]);
        assert_eq!(output.status.code(), Some(1), "{id}");
        assert!(output.stdout.is_empty());
        let error: Value = serde_json::from_slice(&output.stderr).expect("stderr is JSON");
        assert_eq!(error["error"]["code"], "not_found");
    }
}

#[test]
fn show_requires_an_id_and_accepts_full_only_once() {
    for args in [
        &["books", "show", "--full"][..],
        &["books", "show", CHAPTER, "--full", "--full"],
        &["books", "show", CHAPTER, "--typo"],
        &["books", "children", CHAPTER, "--full"],
    ] {
        let output = kb(args);
        assert_eq!(output.status.code(), Some(2), "{args:?}");
        assert!(String::from_utf8_lossy(&output.stderr).contains("show <id> [--full]"));
    }
}

#[test]
fn tools_describes_the_optional_full_flag_and_markdown_field() {
    let show = kb_json(&["tools", "show"]);

    assert_eq!(
        show["command"],
        json!(["kb", "{bank}", "show", "{id}", "{full}", "--json"])
    );
    assert_eq!(show["inputSchema"]["required"], json!(["bank", "id"]));
    assert_eq!(show["inputSchema"]["properties"]["full"]["const"], "--full");
    assert_eq!(
        show["outputSchema"]["properties"]["markdown"]["type"],
        "string"
    );
}

#[test]
fn depends_on_prints_one_line_per_relation_from_any_directory() {
    let output = kb(&["books", "depends-on", "clean-code/error-handling"]);
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "builds-on\tclean-code/functions\tFunctions that do one thing come first.\n"
    );
}

#[test]
fn a_usage_error_exits_with_two_and_shows_the_usage() {
    let output = kb(&["books", "frobnicate"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("Usage: kb"));
}

#[test]
fn an_unknown_node_exits_with_one() {
    let output = kb(&["books", "show", "clean-code/eror-handling"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
}

#[test]
fn json_output_is_one_object_an_agent_can_parse() {
    let output = kb(&["books", "--json", "depends-on", "clean-code/error-handling"]);
    assert!(output.status.success());
    let answer: serde_json::Value = serde_json::from_slice(&output.stdout).expect("stdout is JSON");
    assert_eq!(answer["items"][0]["id"], "clean-code/functions");
    assert_eq!(answer["items"][0]["kind"], "builds-on");
}

#[test]
fn tools_describes_every_command_without_a_bank() {
    let output = Command::new(env!("CARGO_BIN_EXE_kb"))
        .args(["tools"])
        .env("KB_NO_UPDATE_CHECK", "1")
        .env_remove("XDG_DATA_HOME")
        .env_remove("HOME")
        .output()
        .expect("kb runs");
    assert!(output.status.success());
    let tools: serde_json::Value = serde_json::from_slice(&output.stdout).expect("stdout is JSON");
    let names: Vec<&str> = tools["tools"]
        .as_array()
        .expect("a tools list")
        .iter()
        .filter_map(|tool| tool["name"].as_str())
        .collect();
    assert!(names.contains(&"search") && names.contains(&"dependents"));
}

#[test]
fn with_json_an_error_is_one_json_line_on_stderr_with_a_code() {
    let missing = kb(&["books", "show", "nope", "--json"]);
    assert_eq!(missing.status.code(), Some(1));
    assert!(missing.stdout.is_empty());
    let error: serde_json::Value = serde_json::from_slice(&missing.stderr).expect("stderr is JSON");
    assert_eq!(error["error"]["code"], "not_found");

    let usage = kb(&["books", "frobnicate", "--json"]);
    assert_eq!(usage.status.code(), Some(2));
    let error: serde_json::Value = serde_json::from_slice(&usage.stderr).expect("stderr is JSON");
    assert_eq!(error["error"]["code"], "usage");
    assert_eq!(error["error"]["message"], "unknown command \"frobnicate\"");
}

#[test]
fn list_stops_at_the_count_and_says_how_many_it_left_out() {
    let output = kb(&["books", "list", "1"]);
    assert!(output.status.success());
    assert_eq!(String::from_utf8_lossy(&output.stdout).lines().count(), 1);
    assert!(
        String::from_utf8_lossy(&output.stderr)
            .contains("kb: 2 more not shown; give a count of 3 to see all")
    );
}
