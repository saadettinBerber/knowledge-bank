use std::{
    path::Path,
    process::{Command, Output},
};

/// Runs `kb` from `/`, with the fixture folder as the XDG data home.
fn kb(arguments: &[&str]) -> Output {
    let data_home = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    Command::new(env!("CARGO_BIN_EXE_kb"))
        .args(arguments)
        .current_dir("/")
        .env("XDG_DATA_HOME", data_home)
        .output()
        .expect("kb runs")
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
